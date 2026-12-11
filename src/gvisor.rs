//! Operator-managed native AMD64 profile for a dedicated Linux worker.

mod artifact;
mod launcher;

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use crate::backend::{Invocation, RunError, RunResult, RuntimeBackend};
use crate::{
    Access, ArtifactKind, BackendCapabilities, CancellationToken, CapturedStream, Interruption,
    IsolationBoundary, Limits, MAX_ARTIFACT_BYTES, MAX_ARTIFACT_NAME_BYTES, MAX_INPUT_BYTES,
    MAX_REGISTERED_ARTIFACTS, MemoryAccounting, Outcome, Requirement, Sha256Digest,
};

pub const RUNSC_RELEASE: &str = "20261207.3";

/// The smallest memory limit the native profile accepts.
pub const MIN_MEMORY_BYTES: usize = 64 * 1024 * 1024;
const MAX_REGISTERED_NATIVE_BYTES: usize = 64 * 1024 * 1024;
const PROFILE: BackendCapabilities = BackendCapabilities {
    artifact: ArtifactKind::LinuxStaticElf,
    isolation: IsolationBoundary::GvisorSandbox,
    memory: MemoryAccounting::WorkloadCgroupMemory,
    deadline: Interruption::SupervisorEnforced,
    cancellation: Interruption::SupervisorEnforced,
    network: Access::SandboxLocal,
    host_filesystem: Access::Denied,
    limits: Limits {
        timeout: Duration::from_secs(15),
        memory_bytes: 256 * 1024 * 1024,
        output_bytes: 64 * 1024,
    },
    max_input_bytes: MAX_INPUT_BYTES,
};

pub(crate) fn supports_limits(profile: &BackendCapabilities, limits: Limits) -> bool {
    profile.supports_limits(limits) && limits.memory_bytes >= MIN_MEMORY_BYTES
}

#[derive(Debug)]
pub enum GvisorError {
    UnsupportedHost,
    Configuration(&'static str),
    IntegrityMismatch,
    InvalidArtifact(&'static str),
    DuplicateArtifact,
    RegistryFull,
    UnknownArtifact,
    InvalidLimits,
    InputTooLarge,
    UnsupportedRequirement(Requirement),
    Io(io::Error),
    Runtime(&'static str),
    RuntimeCommand {
        action: &'static str,
        status: std::process::ExitStatus,
        stderr: String,
    },
    CleanupFailed {
        original: Outcome,
        cause: Box<GvisorError>,
        execution_error: Option<Box<GvisorError>>,
    },
    Quarantined,
}

impl std::fmt::Display for GvisorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => error.fmt(f),
            Self::Configuration(reason) | Self::InvalidArtifact(reason) | Self::Runtime(reason) => {
                f.write_str(reason)
            }
            Self::UnsupportedHost => f.write_str("gVisor requires a Linux AMD64 worker"),
            Self::IntegrityMismatch => f.write_str("gVisor runtime or artifact digest mismatch"),
            Self::DuplicateArtifact => f.write_str("artifact name is already registered"),
            Self::RegistryFull => f.write_str("native registry budget exceeded"),
            Self::UnknownArtifact => f.write_str("unknown native artifact"),
            Self::InvalidLimits => f.write_str("unsupported native resource limits"),
            Self::InputTooLarge => f.write_str("native input exceeds the byte limit"),
            Self::UnsupportedRequirement(required) => {
                write!(f, "unsupported native requirement {required:?}")
            }
            Self::RuntimeCommand { action, status, .. } => {
                write!(f, "runsc {action} failed ({status})")
            }
            Self::CleanupFailed {
                original, cause, ..
            } => write!(
                f,
                "native cleanup could not be confirmed after {original:?} ({cause})"
            ),
            Self::Quarantined => f.write_str("native executor is quarantined after failed cleanup"),
        }
    }
}

impl std::error::Error for GvisorError {}

impl From<io::Error> for GvisorError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug)]
pub struct NativeExecution {
    pub artifact_digest: Sha256Digest,
    pub outcome: Outcome,
    pub exit_code: Option<i32>,
    pub stdout: CapturedStream,
    pub stderr: CapturedStream,
    pub elapsed: Duration,
    pub infrastructure_error: Option<GvisorError>,
}

/// Construct this executor only inside a dedicated, operator-managed worker.
pub struct GvisorExecutor {
    backend: launcher::Launcher,
    artifacts: HashMap<String, (Sha256Digest, Vec<u8>)>,
    registered_bytes: usize,
}

impl GvisorExecutor {
    /// Probe the installed release, scratch directory and cgroup delegation.
    /// All paths are operator configuration. Execution requests supply no paths.
    pub fn open(
        release_dir: &Path,
        scratch: &Path,
        cgroup_parent: &Path,
    ) -> Result<Self, GvisorError> {
        Ok(Self {
            backend: launcher::Launcher::open(release_dir, scratch, cgroup_parent)?,
            artifacts: HashMap::new(),
            registered_bytes: 0,
        })
    }

    pub fn capabilities(&self) -> &BackendCapabilities {
        self.backend.capabilities()
    }

    pub fn register(
        &mut self,
        name: &str,
        elf: &[u8],
        digest: Sha256Digest,
    ) -> Result<(), GvisorError> {
        if name.is_empty() || name.len() > MAX_ARTIFACT_NAME_BYTES || elf.len() > MAX_ARTIFACT_BYTES
        {
            return Err(GvisorError::InvalidArtifact(
                "invalid native name or artifact size",
            ));
        }
        if self.artifacts.contains_key(name) {
            return Err(GvisorError::DuplicateArtifact);
        }
        if self.artifacts.len() >= MAX_REGISTERED_ARTIFACTS
            || elf.len() > MAX_REGISTERED_NATIVE_BYTES - self.registered_bytes
        {
            return Err(GvisorError::RegistryFull);
        }
        if Sha256Digest::from(Sha256::digest(elf)) != digest {
            return Err(GvisorError::IntegrityMismatch);
        }
        let (prepared, _) = self.backend.prepare(ArtifactKind::LinuxStaticElf, elf)?;
        self.artifacts.insert(name.to_owned(), (digest, prepared));
        self.registered_bytes += elf.len();
        Ok(())
    }

    pub fn execute_checked(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        requirements: &[Requirement],
        cancellation: Option<&CancellationToken>,
    ) -> Result<NativeExecution, GvisorError> {
        self.execute_checked_at(
            name,
            input,
            limits,
            requirements,
            cancellation,
            Instant::now(),
        )
    }

    pub(crate) fn is_quarantined(&self) -> bool {
        self.backend.is_quarantined()
    }

    pub(crate) fn artifact_digest(&self, name: &str) -> Option<Sha256Digest> {
        self.artifacts.get(name).map(|(digest, _)| *digest)
    }

    pub(crate) fn execute_checked_at(
        &mut self,
        name: &str,
        input: Vec<u8>,
        limits: Limits,
        requirements: &[Requirement],
        cancellation: Option<&CancellationToken>,
        started: Instant,
    ) -> Result<NativeExecution, GvisorError> {
        let profile = self.capabilities();
        if let Some(&rejected) = requirements.iter().find(|&&r| !profile.supports(r)) {
            return Err(GvisorError::UnsupportedRequirement(rejected));
        }
        if !supports_limits(profile, limits) {
            return Err(GvisorError::InvalidLimits);
        }
        if input.len() > profile.max_input_bytes {
            return Err(GvisorError::InputTooLarge);
        }
        let (digest, elf) = self
            .artifacts
            .get(name)
            .ok_or(GvisorError::UnknownArtifact)?;
        let RunResult {
            outcome,
            exit_code,
            stdout,
            stderr,
            infrastructure_error,
        } = self
            .backend
            .execute(
                elf,
                Invocation {
                    input,
                    limits,
                    deadline: started + limits.timeout,
                    cancellation,
                },
            )
            .map_err(|error| match error {
                RunError::Start(error) => error,
                RunError::CleanupFailed { cause, .. } => cause,
            })?;
        Ok(NativeExecution {
            artifact_digest: *digest,
            outcome,
            exit_code,
            stdout,
            stderr,
            elapsed: started.elapsed(),
            infrastructure_error,
        })
    }
}
