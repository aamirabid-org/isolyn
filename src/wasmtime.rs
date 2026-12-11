//! The in-process WebAssembly runtime: WASI Preview 1 command modules on
//! Wasmtime, with a fresh instance per execution.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::backend::{Invocation, RunError, RuntimeBackend};
use crate::wasmtime_backend::WasmtimeBackend;
use crate::{
    ArtifactKind, BackendCapabilities, CancellationToken, CapturedStream, Limits,
    MAX_ARTIFACT_BYTES, MAX_ARTIFACT_NAME_BYTES, MAX_REGISTERED_ARTIFACTS,
    MAX_REGISTERED_WASM_BYTES, Outcome, Registration, Requirement, RuntimeError, Sha256Digest,
};

#[derive(Debug)]
pub enum WasmtimeError {
    InvalidArtifact(&'static str),
    DigestMismatch,
    DuplicateArtifact,
    RegistryFull,
    UnknownArtifact,
    InvalidLimits,
    InputTooLarge,
    Runtime(RuntimeError),
    DeadlineWorker(std::io::Error),
    CleanupFailed { original: Outcome },
}

impl fmt::Display for WasmtimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArtifact(reason) => write!(f, "invalid WASI artifact: {reason}"),
            Self::DigestMismatch => f.write_str("artifact SHA-256 digest mismatch"),
            Self::DuplicateArtifact => f.write_str("artifact name is already registered"),
            Self::RegistryFull => {
                f.write_str("artifact registry count or source byte budget exceeded")
            }
            Self::UnknownArtifact => f.write_str("artifact is not registered"),
            Self::InvalidLimits => f.write_str("execution limits exceed the supported profile"),
            Self::InputTooLarge => f.write_str("execution input exceeds the byte limit"),
            Self::Runtime(error) => write!(f, "Wasmtime error: {error}"),
            Self::DeadlineWorker(error) => write!(f, "could not start deadline worker: {error}"),
            Self::CleanupFailed { original } => {
                write!(f, "execution cleanup failed after {original:?}")
            }
        }
    }
}

impl Error for WasmtimeError {}

#[derive(Debug)]
pub enum CheckedWasmtimeError {
    UnsupportedRequirement(Requirement),
    Execution(WasmtimeError),
}

impl fmt::Display for CheckedWasmtimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedRequirement(requirement) => {
                write!(f, "the runtime profile does not support {requirement:?}")
            }
            Self::Execution(error) => error.fmt(f),
        }
    }
}

impl Error for CheckedWasmtimeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UnsupportedRequirement(_) => None,
            Self::Execution(error) => Some(error),
        }
    }
}

#[derive(Debug)]
pub struct WasmExecution {
    pub artifact_digest: Sha256Digest,
    pub outcome: Outcome,
    pub exit_code: Option<i32>,
    pub stdout: CapturedStream,
    pub stderr: CapturedStream,
    pub elapsed: Duration,
    pub infrastructure_error: Option<RuntimeError>,
}

struct Artifact {
    digest: Sha256Digest,
    prepared: <WasmtimeBackend as RuntimeBackend>::Prepared,
}

/// A registry and Wasmtime engine. Each execution holds exclusive access to the engine.
pub struct WasmtimeExecutor {
    backend: WasmtimeBackend,
    artifacts: HashMap<String, Artifact>,
    registered_bytes: usize,
}

impl WasmtimeExecutor {
    pub fn new() -> Result<Self, WasmtimeError> {
        Ok(Self {
            backend: WasmtimeBackend::new()
                .map_err(|error| WasmtimeError::Runtime(RuntimeError::from_wasmtime(&error)))?,
            artifacts: HashMap::new(),
            registered_bytes: 0,
        })
    }

    pub fn capabilities(&self) -> &BackendCapabilities {
        self.backend.capabilities()
    }

    /// Verify, compile and link a local binary module supplied by the operator.
    pub fn register(
        &mut self,
        name: &str,
        wasm: &[u8],
        expected_digest: Sha256Digest,
    ) -> Result<Registration, WasmtimeError> {
        if name.is_empty() || name.len() > MAX_ARTIFACT_NAME_BYTES {
            return Err(WasmtimeError::InvalidArtifact(
                "invalid artifact name length",
            ));
        }
        if wasm.len() > MAX_ARTIFACT_BYTES {
            return Err(WasmtimeError::InvalidArtifact("oversized module"));
        }
        if self.artifacts.contains_key(name) {
            return Err(WasmtimeError::DuplicateArtifact);
        }
        if self.artifacts.len() >= MAX_REGISTERED_ARTIFACTS
            || wasm.len() > MAX_REGISTERED_WASM_BYTES - self.registered_bytes
        {
            return Err(WasmtimeError::RegistryFull);
        }
        let digest: Sha256Digest = Sha256::digest(wasm).into();
        if digest != expected_digest {
            return Err(WasmtimeError::DigestMismatch);
        }
        let (prepared, registration) = self
            .backend
            .prepare(ArtifactKind::WasiPreview1, wasm)
            .map_err(WasmtimeError::InvalidArtifact)?;
        self.artifacts
            .insert(name.to_owned(), Artifact { digest, prepared });
        self.registered_bytes += wasm.len();
        Ok(registration)
    }

    pub fn execute(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
    ) -> Result<WasmExecution, WasmtimeError> {
        self.run(name, input, limits, None, Instant::now())
    }

    /// Execute with a cancellation signal. Cancellation is observed at guest
    /// interruption points and at supported host call boundaries.
    pub fn execute_cancellable(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        cancellation: &CancellationToken,
    ) -> Result<WasmExecution, WasmtimeError> {
        self.run(name, input, limits, Some(cancellation), Instant::now())
    }

    /// Run only if the registered runtime satisfies every requested guarantee.
    pub fn execute_checked(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        requirements: &[Requirement],
        cancellation: Option<&CancellationToken>,
    ) -> Result<WasmExecution, CheckedWasmtimeError> {
        self.execute_checked_at(
            name,
            input,
            limits,
            requirements,
            cancellation,
            Instant::now(),
        )
    }

    pub(crate) fn artifact_digest(&self, name: &str) -> Option<Sha256Digest> {
        self.artifacts.get(name).map(|artifact| artifact.digest)
    }

    pub(crate) fn execute_checked_at(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        requirements: &[Requirement],
        cancellation: Option<&CancellationToken>,
        started: Instant,
    ) -> Result<WasmExecution, CheckedWasmtimeError> {
        let capabilities = self.capabilities();
        if let Some(&requirement) = requirements
            .iter()
            .find(|&&requirement| !capabilities.supports(requirement))
        {
            return Err(CheckedWasmtimeError::UnsupportedRequirement(requirement));
        }
        self.run(name, input, limits, cancellation, started)
            .map_err(CheckedWasmtimeError::Execution)
    }

    fn run(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        cancellation: Option<&CancellationToken>,
        started: Instant,
    ) -> Result<WasmExecution, WasmtimeError> {
        let capabilities = self.capabilities();
        if !capabilities.supports_limits(limits) {
            return Err(WasmtimeError::InvalidLimits);
        }
        if input.len() > capabilities.max_input_bytes {
            return Err(WasmtimeError::InputTooLarge);
        }
        let artifact = self
            .artifacts
            .get(name)
            .ok_or(WasmtimeError::UnknownArtifact)?;
        let result = self
            .backend
            .execute(
                &artifact.prepared,
                Invocation {
                    input,
                    limits,
                    deadline: started + limits.timeout,
                    cancellation,
                },
            )
            .map_err(|error| match error {
                RunError::Start(error) => WasmtimeError::DeadlineWorker(error),
                RunError::CleanupFailed { original, .. } => {
                    WasmtimeError::CleanupFailed { original }
                }
            })?;
        Ok(WasmExecution {
            artifact_digest: artifact.digest,
            outcome: result.outcome,
            exit_code: result.exit_code,
            stdout: result.stdout,
            stderr: result.stderr,
            elapsed: started.elapsed(),
            infrastructure_error: result
                .infrastructure_error
                .as_ref()
                .map(RuntimeError::from_wasmtime),
        })
    }
}
