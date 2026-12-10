//! Synchronous execution of operator-registered WASI Preview 1 commands.

mod deadline;
mod output;
mod profile;

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};
use wasmtime::{Engine, InstancePre, Linker, Module, Trap};
use wasmtime_wasi::I32Exit;

use deadline::DeadlineWorker;
use output::Output;
use profile::State;

pub type Sha256Digest = [u8; 32];

pub const MAX_INPUT_BYTES: usize = 1024 * 1024;
pub const MAX_ARTIFACT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_ARTIFACT_NAME_BYTES: usize = 128;
pub const MAX_REGISTERED_ARTIFACTS: usize = 64;
pub const MAX_REGISTERED_WASM_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Default)]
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
        Self {
            timeout: Duration::from_secs(3),
            memory_bytes: 64 * 1024 * 1024,
            output_bytes: 64 * 1024,
        }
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
    Runtime(wasmtime::Error),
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Succeeded,
    GuestFailed,
    TimedOut,
    Cancelled,
    ResourceExhausted,
    InfrastructureError,
}

#[derive(Debug)]
pub struct Execution {
    pub artifact_digest: Sha256Digest,
    pub outcome: Outcome,
    pub exit_code: Option<i32>,
    pub stdout: CapturedStream,
    pub stderr: CapturedStream,
    pub elapsed: Duration,
    pub infrastructure_error: Option<wasmtime::Error>,
}

struct Artifact {
    digest: Sha256Digest,
    instance: InstancePre<State>,
}

#[derive(Debug)]
pub struct Registration {
    /// Time spent in Wasmtime validating and compiling the module.
    pub compilation: Duration,
}

/// A registry and Wasmtime engine. Each execution holds exclusive access to the engine.
pub struct Executor {
    engine: Engine,
    linker: Linker<State>,
    artifacts: HashMap<String, Artifact>,
    registered_bytes: usize,
}

impl Executor {
    pub fn new() -> Result<Self, ExecutionError> {
        let engine = profile::engine().map_err(ExecutionError::Runtime)?;
        let linker = profile::linker(&engine).map_err(ExecutionError::Runtime)?;
        Ok(Self {
            engine,
            linker,
            artifacts: HashMap::new(),
            registered_bytes: 0,
        })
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
        let started = Instant::now();
        let module = Module::from_binary(&self.engine, wasm)
            .map_err(|_| ExecutionError::InvalidArtifact("invalid or unsupported Wasm binary"))?;
        let compilation = started.elapsed();
        let instance =
            profile::prelink(&self.linker, &module).map_err(ExecutionError::InvalidArtifact)?;
        self.artifacts
            .insert(name.to_owned(), Artifact { digest, instance });
        self.registered_bytes += wasm.len();
        Ok(Registration { compilation })
    }

    pub fn execute(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
    ) -> Result<Execution, ExecutionError> {
        self.run(name, input, limits, None)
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
        self.run(name, input, limits, Some(cancellation))
    }

    fn run(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        cancellation: Option<&CancellationToken>,
    ) -> Result<Execution, ExecutionError> {
        let started = Instant::now();
        let ceiling = Limits::default();
        if limits.timeout.is_zero()
            || limits.timeout > ceiling.timeout
            || limits.memory_bytes > ceiling.memory_bytes
            || limits.output_bytes > ceiling.output_bytes
        {
            return Err(ExecutionError::InvalidLimits);
        }
        if input.len() > MAX_INPUT_BYTES {
            return Err(ExecutionError::InputTooLarge);
        }
        let artifact = self
            .artifacts
            .get(name)
            .ok_or(ExecutionError::UnknownArtifact)?;
        let deadline = started + limits.timeout;
        if let Some(outcome) = interruption(deadline, cancellation) {
            return Ok(Execution {
                artifact_digest: artifact.digest,
                outcome,
                exit_code: None,
                stdout: CapturedStream::default(),
                stderr: CapturedStream::default(),
                elapsed: started.elapsed(),
                infrastructure_error: None,
            });
        }
        let output = Output::new(limits.output_bytes);
        let mut store = profile::store(
            &self.engine,
            input,
            &output,
            limits.memory_bytes,
            deadline,
            cancellation,
        );
        let worker = DeadlineWorker::start(&self.engine, deadline, cancellation)
            .map_err(ExecutionError::DeadlineWorker)?;
        let result = if interruption(deadline, cancellation).is_some() {
            Err(Trap::Interrupt.into())
        } else {
            artifact
                .instance
                .instantiate(&mut store)
                .and_then(|instance| {
                    instance
                        .get_typed_func::<(), ()>(&mut store, "_start")?
                        .call(&mut store, ())
                })
        };
        let (outcome, exit_code, infrastructure_error) = classify(
            result,
            store.data().denied,
            interruption(deadline, cancellation),
        );
        if worker.finish().is_err() {
            return Err(ExecutionError::CleanupFailed { original: outcome });
        }
        drop(store);
        let mut output = output
            .lock()
            .map_err(|_| ExecutionError::CleanupFailed { original: outcome })?;

        Ok(Execution {
            artifact_digest: artifact.digest,
            outcome,
            exit_code,
            stdout: std::mem::take(&mut output.stdout),
            stderr: std::mem::take(&mut output.stderr),
            elapsed: started.elapsed(),
            infrastructure_error,
        })
    }
}

fn interruption(deadline: Instant, cancellation: Option<&CancellationToken>) -> Option<Outcome> {
    if Instant::now() >= deadline {
        Some(Outcome::TimedOut)
    } else if cancellation.is_some_and(CancellationToken::is_cancelled) {
        Some(Outcome::Cancelled)
    } else {
        None
    }
}

fn classify(
    result: wasmtime::Result<()>,
    exhausted: bool,
    interruption: Option<Outcome>,
) -> (Outcome, Option<i32>, Option<wasmtime::Error>) {
    if let Some(outcome) = interruption {
        return (outcome, None, None);
    }
    if exhausted {
        return (Outcome::ResourceExhausted, None, None);
    }
    let Err(error) = result else {
        return (Outcome::Succeeded, Some(0), None);
    };
    if let Some(exit) = error.downcast_ref::<I32Exit>() {
        let outcome = if exit.0 == 0 {
            Outcome::Succeeded
        } else {
            Outcome::GuestFailed
        };
        return (outcome, Some(exit.0), None);
    }
    match error.downcast_ref::<Trap>() {
        Some(Trap::Interrupt) => (Outcome::TimedOut, None, None),
        Some(_) => (Outcome::GuestFailed, None, None),
        None => (Outcome::InfrastructureError, None, Some(error)),
    }
}
