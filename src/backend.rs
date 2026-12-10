use std::time::Instant;

use crate::{CancellationToken, CapturedStream, Limits, Outcome, Registration};

/// Format of the operator-supplied artifact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArtifactKind {
    WasiPreview1,
    OciBundle,
    LinuxStaticElf,
}

/// Boundary provided by the selected runtime profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IsolationBoundary {
    InProcessWasm,
    GvisorSandbox,
}

/// Resource measured by a per-execution memory limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryAccounting {
    GuestLinearMemory,
    WorkloadCgroupMemory,
    HostResidentMemory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interruption {
    /// Interrupts at runtime or host call boundaries.
    Cooperative,
    /// An external supervisor can terminate work blocked in native code.
    SupervisorEnforced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Denied,
    /// Only networking within a single sandbox is available.
    SandboxLocal,
    Allowed,
}

/// An exact requirement an executor must satisfy before starting the workload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Requirement {
    Artifact(ArtifactKind),
    Isolation(IsolationBoundary),
    Memory(MemoryAccounting),
    Deadline(Interruption),
    Cancellation(Interruption),
    Network(Access),
    HostFilesystem(Access),
}

/// Active profile of the selected backend. Limits are ceilings.
#[derive(Clone, Copy, Debug)]
pub struct BackendCapabilities {
    pub artifact: ArtifactKind,
    pub isolation: IsolationBoundary,
    pub memory: MemoryAccounting,
    pub deadline: Interruption,
    pub cancellation: Interruption,
    pub network: Access,
    pub host_filesystem: Access,
    pub limits: Limits,
    pub max_input_bytes: usize,
}

impl BackendCapabilities {
    pub fn supports(&self, requirement: Requirement) -> bool {
        match requirement {
            Requirement::Artifact(kind) => self.artifact == kind,
            Requirement::Isolation(boundary) => self.isolation == boundary,
            Requirement::Memory(accounting) => self.memory == accounting,
            Requirement::Deadline(interruption) => self.deadline == interruption,
            Requirement::Cancellation(interruption) => self.cancellation == interruption,
            Requirement::Network(access) => self.network == access,
            Requirement::HostFilesystem(access) => self.host_filesystem == access,
        }
    }

    pub(crate) fn supports_limits(&self, limits: Limits) -> bool {
        !limits.timeout.is_zero()
            && limits.timeout <= self.limits.timeout
            && limits.memory_bytes <= self.limits.memory_bytes
            && limits.output_bytes <= self.limits.output_bytes
    }
}

pub(crate) struct Invocation<'a> {
    pub input: Vec<u8>,
    pub limits: Limits,
    pub deadline: Instant,
    pub cancellation: Option<&'a CancellationToken>,
}

#[derive(Debug)]
pub(crate) enum RunError<E> {
    Start(E),
    CleanupFailed { original: Outcome, cause: E },
}

pub(crate) struct RunResult<E> {
    pub outcome: Outcome,
    pub exit_code: Option<i32>,
    pub stdout: CapturedStream,
    pub stderr: CapturedStream,
    pub infrastructure_error: Option<E>,
}

pub(crate) trait RuntimeBackend {
    type Prepared;
    type PrepareError;
    type StartError;
    type Diagnostic;

    fn capabilities(&self) -> &BackendCapabilities;

    /// Prepare an artifact for execution by this backend instance.
    fn prepare(
        &self,
        kind: ArtifactKind,
        bytes: &[u8],
    ) -> Result<(Self::Prepared, Registration), Self::PrepareError>;

    /// Run with validated limits and input. Terminate and clean up before
    /// returning a result, or report cleanup failure with the original outcome.
    fn execute(
        &mut self,
        artifact: &Self::Prepared,
        invocation: Invocation<'_>,
    ) -> Result<RunResult<Self::Diagnostic>, RunError<Self::StartError>>;
}

#[cfg(test)]
mod tests;
