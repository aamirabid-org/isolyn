//! Synchronous execution of operator-registered workloads.

mod backend;
mod deadline;
pub mod engine;
#[cfg(unix)]
pub mod gvisor;
mod output;
mod profile;
#[cfg(test)]
mod test_rng;
mod wasmtime_backend;

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub use backend::{
    Access, ArtifactKind, BackendCapabilities, Interruption, IsolationBoundary, MemoryAccounting,
    Requirement,
};
use backend::{Invocation, RunError, RuntimeBackend};
use sha2::{Digest, Sha256};
use wasmtime_backend::{WASMTIME_LIMITS, WasmtimeBackend};

pub type Sha256Digest = [u8; 32];

/// The SHA-256 digest of an artifact, in the form registration expects.
pub fn sha256(bytes: &[u8]) -> Sha256Digest {
    Sha256::digest(bytes).into()
}

pub const MAX_INPUT_BYTES: usize = 1024 * 1024;
pub const MAX_ARTIFACT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_ARTIFACT_NAME_BYTES: usize = 128;
pub const MAX_REGISTERED_ARTIFACTS: usize = 64;
pub const MAX_REGISTERED_WASM_BYTES: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapturedStream {
    pub bytes: Vec<u8>,
    pub truncated: bool,
}

/// A one-way cancellation signal that can be shared between threads.
#[derive(Clone, Debug, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

/// Per-run limits. Defaults are also the ceilings for this profile.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub timeout: Duration,
    /// Maximum size of the guest's linear memory, in bytes.
    pub memory_bytes: usize,
    /// Combined retention budget for stdout and stderr.
    pub output_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        WASMTIME_LIMITS
    }
}

#[derive(Debug)]
pub enum ExecutionError {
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

impl fmt::Display for ExecutionError {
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

impl Error for ExecutionError {}

#[derive(Debug)]
pub enum CheckedExecutionError {
    UnsupportedRequirement(Requirement),
    Execution(ExecutionError),
}

impl fmt::Display for CheckedExecutionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedRequirement(requirement) => {
                write!(f, "the runtime profile does not support {requirement:?}")
            }
            Self::Execution(error) => error.fmt(f),
        }
    }
}

impl Error for CheckedExecutionError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::UnsupportedRequirement(_) => None,
            Self::Execution(error) => Some(error),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    GuestFailed,
    TimedOut,
    Cancelled,
    ResourceExhausted,
    InfrastructureError,
}

/// A runtime diagnostic. It keeps the backend's message and each underlying
/// cause as text, so callers do not depend on backend error types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeError {
    chain: Vec<String>,
}

impl RuntimeError {
    pub(crate) fn from_wasmtime(error: &wasmtime::Error) -> Self {
        Self {
            chain: error.chain().map(ToString::to_string).collect(),
        }
    }

    /// The outermost message.
    pub fn message(&self) -> &str {
        self.chain.first().map_or("", String::as_str)
    }

    /// Every message, from the outermost to the root cause.
    pub fn chain(&self) -> impl Iterator<Item = &str> {
        self.chain.iter().map(String::as_str)
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.chain.join(": "))
    }
}

impl Error for RuntimeError {}

#[derive(Debug)]
pub struct Execution {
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

#[derive(Debug)]
pub struct Registration {
    /// Time spent in Wasmtime validating and compiling the module.
    pub compilation: Duration,
}

/// A registry and Wasmtime engine. Each execution holds exclusive access to the engine.
pub struct Executor {
    backend: WasmtimeBackend,
    artifacts: HashMap<String, Artifact>,
    registered_bytes: usize,
}

impl Executor {
    pub fn new() -> Result<Self, ExecutionError> {
        Ok(Self {
            backend: WasmtimeBackend::new()
                .map_err(|error| ExecutionError::Runtime(RuntimeError::from_wasmtime(&error)))?,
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
    ) -> Result<Registration, ExecutionError> {
        if name.is_empty() || name.len() > MAX_ARTIFACT_NAME_BYTES {
            return Err(ExecutionError::InvalidArtifact(
                "invalid artifact name length",
            ));
        }
        if wasm.len() > MAX_ARTIFACT_BYTES {
            return Err(ExecutionError::InvalidArtifact("oversized module"));
        }
        if self.artifacts.contains_key(name) {
            return Err(ExecutionError::DuplicateArtifact);
        }
        if self.artifacts.len() >= MAX_REGISTERED_ARTIFACTS
            || wasm.len() > MAX_REGISTERED_WASM_BYTES - self.registered_bytes
        {
            return Err(ExecutionError::RegistryFull);
        }
        let digest: Sha256Digest = Sha256::digest(wasm).into();
        if digest != expected_digest {
            return Err(ExecutionError::DigestMismatch);
        }
        let (prepared, registration) = self
            .backend
            .prepare(ArtifactKind::WasiPreview1, wasm)
            .map_err(ExecutionError::InvalidArtifact)?;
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
    ) -> Result<Execution, ExecutionError> {
        // THROWAWAY: injected slowdown to demonstrate the D8 warning band.
        let spin = Instant::now();
        while spin.elapsed() < std::time::Duration::from_micros(40) {
            std::hint::spin_loop();
        }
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
    ) -> Result<Execution, ExecutionError> {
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
    ) -> Result<Execution, CheckedExecutionError> {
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
    ) -> Result<Execution, CheckedExecutionError> {
        let capabilities = self.capabilities();
        if let Some(&requirement) = requirements
            .iter()
            .find(|&&requirement| !capabilities.supports(requirement))
        {
            return Err(CheckedExecutionError::UnsupportedRequirement(requirement));
        }
        self.run(name, input, limits, cancellation, started)
            .map_err(CheckedExecutionError::Execution)
    }

    fn run(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        cancellation: Option<&CancellationToken>,
        started: Instant,
    ) -> Result<Execution, ExecutionError> {
        let capabilities = self.capabilities();
        if !capabilities.supports_limits(limits) {
            return Err(ExecutionError::InvalidLimits);
        }
        if input.len() > capabilities.max_input_bytes {
            return Err(ExecutionError::InputTooLarge);
        }
        let artifact = self
            .artifacts
            .get(name)
            .ok_or(ExecutionError::UnknownArtifact)?;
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
                RunError::Start(error) => ExecutionError::DeadlineWorker(error),
                RunError::CleanupFailed { original, .. } => {
                    ExecutionError::CleanupFailed { original }
                }
            })?;
        Ok(Execution {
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
