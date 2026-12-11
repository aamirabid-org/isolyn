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
pub mod wasmtime;
mod wasmtime_backend;

use std::error::Error;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub use backend::{
    Access, ArtifactKind, BackendCapabilities, Interruption, IsolationBoundary, MemoryAccounting,
    Requirement,
};
use sha2::{Digest, Sha256};
use wasmtime_backend::WASMTIME_LIMITS;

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
    pub(crate) fn from_wasmtime(error: &::wasmtime::Error) -> Self {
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
pub struct Registration {
    /// Time spent in Wasmtime validating and compiling the module.
    pub compilation: Duration,
}

fn   validation_badly_formatted( ) {}
