//! Synchronous policy selection and admission for operator-managed executors.

mod admission;

use std::collections::HashMap;
use std::fmt;
use std::num::NonZeroUsize;
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

use crate::wasmtime::{CheckedWasmtimeError, WasmExecution, WasmtimeError, WasmtimeExecutor};
use crate::{
    Access, BackendCapabilities, CancellationToken, CapturedStream, Limits,
    MAX_ARTIFACT_NAME_BYTES, MAX_REGISTERED_ARTIFACTS, Outcome, Requirement, Sha256Digest,
};

use admission::Admission;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    Wasmtime,
    Gvisor,
}

impl Runtime {
    const ALL: [Self; 2] = [Self::Wasmtime, Self::Gvisor];

    fn index(self) -> usize {
        match self {
            Self::Wasmtime => 0,
            Self::Gvisor => 1,
        }
    }

    fn supports_limits(self, profile: &BackendCapabilities, limits: Limits) -> bool {
        match self {
            Self::Wasmtime => profile.supports_limits(limits),
            #[cfg(unix)]
            Self::Gvisor => crate::gvisor::supports_limits(profile, limits),
            #[cfg(not(unix))]
            Self::Gvisor => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preference {
    Auto,
    Explicit(Runtime),
}

/// Each worker owns one executor and runs up to one request at a time.
pub enum Worker {
    Wasmtime(WasmtimeExecutor),
    #[cfg(unix)]
    Gvisor(crate::gvisor::GvisorExecutor),
}

impl Worker {
    fn runtime(&self) -> Runtime {
        match self {
            Self::Wasmtime(_) => Runtime::Wasmtime,
            #[cfg(unix)]
            Self::Gvisor(_) => Runtime::Gvisor,
        }
    }

    fn profile(&self) -> BackendCapabilities {
        match self {
            Self::Wasmtime(worker) => *worker.capabilities(),
            #[cfg(unix)]
            Self::Gvisor(worker) => *worker.capabilities(),
        }
    }

    fn is_quarantined(&self) -> bool {
        match self {
            Self::Wasmtime(_) => false,
            #[cfg(unix)]
            Self::Gvisor(worker) => worker.is_quarantined(),
        }
    }

    fn artifact_digest(&self, name: &str) -> Option<Sha256Digest> {
        match self {
            Self::Wasmtime(worker) => worker.artifact_digest(name),
            #[cfg(unix)]
            Self::Gvisor(worker) => worker.artifact_digest(name),
        }
    }

    fn execute(
        &mut self,
        artifact: &str,
        request: Request<'_>,
        requirements: &[Requirement],
        submitted: Instant,
    ) -> Result<CompletedExecution, BackendError> {
        match self {
            Self::Wasmtime(worker) => worker
                .execute_checked_at(
                    artifact,
                    request.input,
                    request.limits,
                    requirements,
                    request.cancellation,
                    submitted,
                )
                .map(CompletedExecution::Wasmtime)
                .map_err(BackendError::Wasmtime),
            #[cfg(unix)]
            Self::Gvisor(worker) => worker
                .execute_checked_at(
                    artifact,
                    request.input,
                    request.limits,
                    requirements,
                    request.cancellation,
                    submitted,
                )
                .map(CompletedExecution::Gvisor)
                .map_err(BackendError::Gvisor),
        }
    }
}

/// An operator-approved binding to an artifact already prepared in every worker
/// for this runtime.
#[derive(Clone, Copy)]
pub struct Variant<'a> {
    pub runtime: Runtime,
    pub artifact: &'a str,
    pub digest: Sha256Digest,
}

pub struct Request<'a> {
    pub workload: &'a str,
    pub preference: Preference,
    pub input: Vec<u8>,
    pub limits: Limits,
    pub requirements: &'a [Requirement],
    pub cancellation: Option<&'a CancellationToken>,
}

pub struct Policy {
    priority: Vec<Runtime>,
    requirements: Vec<Requirement>,
    ceilings: Limits,
    allow_sandbox_loopback: bool,
}

impl Policy {
    /// The priority list also defines the allowed runtimes. An empty list
    /// permits no execution. Sandbox-local networking requires operator opt-in.
    pub fn new(
        priority: &[Runtime],
        requirements: &[Requirement],
        ceilings: Limits,
        allow_sandbox_loopback: bool,
    ) -> Result<Self, EngineError> {
        if priority.len() > 2 || (priority.len() == 2 && priority[0] == priority[1]) {
            return Err(EngineError::InvalidPriority);
        }
        Ok(Self {
            priority: priority.to_vec(),
            requirements: merge_requirements(&[], requirements)?,
            ceilings,
            allow_sandbox_loopback,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateStatus {
    Selected,
    LowerPriority,
    ExcludedByPreference,
    DisabledByPolicy,
    NetworkDisabledByPolicy,
    HostFilesystemDisabledByPolicy,
    NoVariant,
    Unavailable,
    Unsupported(Requirement),
    InvalidLimits,
    InputTooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub runtime: Runtime,
    pub status: CandidateStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    pub selected: Option<Runtime>,
    /// Always in Wasmtime, gVisor order. Priority is reflected in the status.
    pub candidates: [Candidate; 2],
}

#[derive(Debug)]
pub enum EngineError {
    InvalidPriority,
    TooManyRequirements,
    ConflictingRequirements(Requirement, Requirement),
    InvalidWorkload,
    DuplicateWorkload,
    RegistryFull,
    InvalidVariant(Runtime),
    UnknownWorkload,
    NoEligibleRuntime(Decision),
    QueueFull,
    TimedOut,
    Cancelled,
    Unavailable(Runtime),
    CapacityQuarantined,
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPriority => {
                f.write_str("runtime priority contains duplicate or excess entries")
            }
            Self::TooManyRequirements => f.write_str("too many capability requirements"),
            Self::ConflictingRequirements(left, right) => {
                write!(f, "conflicting requirements {left:?} and {right:?}")
            }
            Self::InvalidWorkload => f.write_str("invalid workload name or variant count"),
            Self::DuplicateWorkload => f.write_str("workload name is already registered"),
            Self::RegistryFull => f.write_str("workload registry is full"),
            Self::InvalidVariant(runtime) => {
                write!(f, "invalid or unprepared workload variant for {runtime:?}")
            }
            Self::UnknownWorkload => f.write_str("workload is not registered"),
            Self::NoEligibleRuntime(decision) => {
                write!(f, "no eligible runtime ({:?})", decision.candidates)
            }
            Self::QueueFull => f.write_str("execution queue is full"),
            Self::TimedOut => f.write_str("execution deadline elapsed before admission"),
            Self::Cancelled => f.write_str("execution cancelled before admission"),
            Self::Unavailable(runtime) => {
                write!(f, "{runtime:?} became unavailable before admission")
            }
            Self::CapacityQuarantined => {
                f.write_str("all global capacity is held by quarantined executions")
            }
        }
    }
}

impl std::error::Error for EngineError {}

#[derive(Debug)]
pub enum CompletedExecution {
    Wasmtime(WasmExecution),
    #[cfg(unix)]
    Gvisor(crate::gvisor::NativeExecution),
}

/// Applies the same expression to whichever runtime produced the result.
macro_rules! each_runtime {
    ($value:expr, $e:ident => $body:expr) => {
        match $value {
            CompletedExecution::Wasmtime($e) => $body,
            #[cfg(unix)]
            CompletedExecution::Gvisor($e) => $body,
        }
    };
}

/// Runtime-independent access to a completed execution.
impl CompletedExecution {
    pub fn runtime(&self) -> Runtime {
        match self {
            Self::Wasmtime(_) => Runtime::Wasmtime,
            #[cfg(unix)]
            Self::Gvisor(_) => Runtime::Gvisor,
        }
    }

    pub fn artifact_digest(&self) -> Sha256Digest {
        each_runtime!(self, e => e.artifact_digest)
    }

    pub fn outcome(&self) -> Outcome {
        each_runtime!(self, e => e.outcome)
    }

    pub fn exit_code(&self) -> Option<i32> {
        each_runtime!(self, e => e.exit_code)
    }

    pub fn stdout(&self) -> &CapturedStream {
        each_runtime!(self, e => &e.stdout)
    }

    pub fn stderr(&self) -> &CapturedStream {
        each_runtime!(self, e => &e.stderr)
    }

    /// Time from submission to the result, including admission.
    pub fn elapsed(&self) -> Duration {
        each_runtime!(self, e => e.elapsed)
    }

    /// The infrastructure diagnostic reported alongside the outcome, if any.
    pub fn diagnostic(&self) -> Option<&(dyn std::error::Error + 'static)> {
        each_runtime!(self, e => e
            .infrastructure_error
            .as_ref()
            .map(|error| error as &(dyn std::error::Error + 'static)))
    }
}

#[derive(Debug)]
pub enum BackendError {
    Wasmtime(CheckedWasmtimeError),
    #[cfg(unix)]
    Gvisor(crate::gvisor::GvisorError),
}

impl BackendError {
    fn requires_quarantine(&self) -> bool {
        match self {
            Self::Wasmtime(error) => matches!(
                error,
                CheckedWasmtimeError::Execution(WasmtimeError::CleanupFailed { .. })
            ),
            #[cfg(unix)]
            Self::Gvisor(error) => matches!(
                error,
                crate::gvisor::GvisorError::CleanupFailed { .. }
                    | crate::gvisor::GvisorError::Quarantined
            ),
        }
    }
}

impl fmt::Display for BackendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wasmtime(error) => error.fmt(f),
            #[cfg(unix)]
            Self::Gvisor(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for BackendError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Wasmtime(error) => Some(error),
            #[cfg(unix)]
            Self::Gvisor(error) => Some(error),
        }
    }
}

#[derive(Debug)]
pub struct Report {
    pub decision: Decision,
    /// Time from submission until a worker was acquired.
    pub admission_elapsed: Duration,
    pub execution: Result<CompletedExecution, BackendError>,
}

impl Report {
    /// The terminal outcome. A backend error that prevented a result is an
    /// infrastructure error.
    pub fn outcome(&self) -> Outcome {
        self.execution
            .as_ref()
            .map_or(Outcome::InfrastructureError, CompletedExecution::outcome)
    }
}

/// A point-in-time view of admission state. Per-runtime arrays use Wasmtime,
/// gVisor order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Capacity {
    /// Workers waiting for a request.
    pub idle: [usize; 2],
    /// Workers not retired after unconfirmed cleanup.
    pub healthy: [usize; 2],
    /// Admitted executions, including quarantined capacity.
    pub in_flight: usize,
    pub queued: usize,
    /// Global slots held by executions whose cleanup was not confirmed.
    pub quarantined: usize,
    pub max_in_flight: usize,
    pub max_queued: usize,
}

/// A bounded pool of existing executors. Register workload bindings before
/// sharing the engine with request threads.
pub struct Engine {
    policy: Policy,
    profiles: [Option<BackendCapabilities>; 2],
    workloads: HashMap<String, [Option<String>; 2]>,
    admission: Mutex<Admission>,
    changed: Condvar,
}

impl Engine {
    /// Worker counts set per-runtime concurrency limits. The global limit
    /// applies across both runtimes. A queue limit of zero rejects all waiting.
    pub fn new(
        policy: Policy,
        workers: Vec<Worker>,
        max_in_flight: NonZeroUsize,
        max_queued: usize,
    ) -> Self {
        let mut profiles = [None; 2];
        for worker in &workers {
            profiles[worker.runtime().index()] = Some(worker.profile());
        }
        Self {
            policy,
            profiles,
            workloads: HashMap::new(),
            admission: Mutex::new(Admission::new(workers, max_in_flight, max_queued)),
            changed: Condvar::new(),
        }
    }

    pub fn register_workload(
        &mut self,
        name: &str,
        variants: &[Variant<'_>],
    ) -> Result<(), EngineError> {
        if name.is_empty()
            || name.len() > MAX_ARTIFACT_NAME_BYTES
            || !(1..=2).contains(&variants.len())
        {
            return Err(EngineError::InvalidWorkload);
        }
        if self.workloads.contains_key(name) {
            return Err(EngineError::DuplicateWorkload);
        }
        if self.workloads.len() >= MAX_REGISTERED_ARTIFACTS {
            return Err(EngineError::RegistryFull);
        }
        let state = self
            .admission
            .get_mut()
            .expect("execution admission state is poisoned");
        let mut bindings = [None, None];
        for variant in variants {
            let i = variant.runtime.index();
            if bindings[i].is_some()
                || state.workers[i].is_empty()
                || state.workers[i]
                    .iter()
                    .any(|w| w.artifact_digest(variant.artifact) != Some(variant.digest))
            {
                return Err(EngineError::InvalidVariant(variant.runtime));
            }
            bindings[i] = Some(variant.artifact.to_owned());
        }
        self.workloads.insert(name.to_owned(), bindings);
        Ok(())
    }

    /// The capability profile of a configured runtime.
    pub fn profile(&self, runtime: Runtime) -> Option<BackendCapabilities> {
        self.profiles[runtime.index()]
    }

    /// The operator's limit ceilings.
    pub fn ceilings(&self) -> Limits {
        self.policy.ceilings
    }

    /// Whether a configured runtime's profile accepts these limits, ignoring
    /// the operator's ceilings.
    pub fn supports_limits(&self, runtime: Runtime, limits: Limits) -> bool {
        self.profiles[runtime.index()]
            .is_some_and(|profile| runtime.supports_limits(&profile, limits))
    }

    pub fn capacity(&self) -> Capacity {
        self.lock_admission().capacity()
    }

    /// Inspect the current policy decision without reserving a worker.
    pub fn select(&self, request: &Request<'_>) -> Result<Decision, EngineError> {
        Ok(self.resolve(request)?.1)
    }

    /// Select once, wait for admission within the original deadline, and
    /// dispatch to the selected executor.
    pub fn execute(&self, request: Request<'_>) -> Result<Report, EngineError> {
        let submitted = Instant::now();
        let (requirements, decision) = self.resolve(&request)?;
        let runtime = decision
            .selected
            .ok_or(EngineError::NoEligibleRuntime(decision))?;
        let artifact = self.workloads[request.workload][runtime.index()]
            .as_deref()
            .expect("selected a registered variant");
        let mut lease = self.acquire(
            runtime,
            submitted + request.limits.timeout,
            request.cancellation,
        )?;
        let admission_elapsed = submitted.elapsed();
        let execution = lease
            .worker()
            .execute(artifact, request, &requirements, submitted);
        if !execution
            .as_ref()
            .is_err_and(BackendError::requires_quarantine)
        {
            lease.recycle();
        }
        Ok(Report {
            decision,
            admission_elapsed,
            execution,
        })
    }

    fn resolve(&self, request: &Request<'_>) -> Result<(Vec<Requirement>, Decision), EngineError> {
        let requirements = merge_requirements(&self.policy.requirements, request.requirements)?;
        let variants = self
            .workloads
            .get(request.workload)
            .ok_or(EngineError::UnknownWorkload)?;
        let healthy = self.lock_admission().healthy;
        let mut candidates = Runtime::ALL.map(|runtime| {
            let status = self.check_candidate(
                runtime,
                variants[runtime.index()].is_some(),
                healthy[runtime.index()] != 0,
                request,
                &requirements,
            );
            Candidate { runtime, status }
        });
        let selected =
            self.policy.priority.iter().copied().find(|runtime| {
                candidates[runtime.index()].status == CandidateStatus::LowerPriority
            });
        if let Some(runtime) = selected {
            candidates[runtime.index()].status = CandidateStatus::Selected;
        }
        Ok((
            requirements,
            Decision {
                selected,
                candidates,
            },
        ))
    }

    fn check_candidate(
        &self,
        runtime: Runtime,
        registered: bool,
        healthy: bool,
        request: &Request<'_>,
        requirements: &[Requirement],
    ) -> CandidateStatus {
        use CandidateStatus::*;
        if matches!(request.preference, Preference::Explicit(other) if runtime != other) {
            return ExcludedByPreference;
        }
        if !self.policy.priority.contains(&runtime) {
            return DisabledByPolicy;
        }
        let Some(profile) = self.profiles[runtime.index()].filter(|_| healthy) else {
            return Unavailable;
        };
        if !registered {
            return NoVariant;
        }
        if profile.host_filesystem != Access::Denied {
            return HostFilesystemDisabledByPolicy;
        }
        if profile.network != Access::Denied
            && !(profile.network == Access::SandboxLocal && self.policy.allow_sandbox_loopback)
        {
            return NetworkDisabledByPolicy;
        }
        if let Some(&requirement) = requirements.iter().find(|&&r| !profile.supports(r)) {
            return Unsupported(requirement);
        }
        let requested = request.limits;
        let ceiling = self.policy.ceilings;
        if requested.timeout > ceiling.timeout
            || requested.memory_bytes > ceiling.memory_bytes
            || requested.output_bytes > ceiling.output_bytes
            || !runtime.supports_limits(&profile, requested)
        {
            return InvalidLimits;
        }
        if request.input.len() > profile.max_input_bytes {
            return InputTooLarge;
        }
        LowerPriority
    }
}

fn merge_requirements(
    left: &[Requirement],
    right: &[Requirement],
) -> Result<Vec<Requirement>, EngineError> {
    if right.len() > 7 {
        return Err(EngineError::TooManyRequirements);
    }
    let mut merged = left.to_vec();
    for &requirement in right {
        let kind = std::mem::discriminant(&requirement);
        if let Some(&existing) = merged.iter().find(|r| std::mem::discriminant(*r) == kind) {
            if existing != requirement {
                return Err(EngineError::ConflictingRequirements(existing, requirement));
            }
        } else {
            merged.push(requirement);
        }
    }
    Ok(merged)
}

#[cfg(test)]
mod tests;
