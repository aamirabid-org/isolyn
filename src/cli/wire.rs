//! The JSON execution contract shared by `isolyn run` and the HTTP service.
//! Policy, selection and admission stay in the managed engine. This module
//! only translates requests and results.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use isolyn::engine::{
    BackendError, CandidateStatus, Decision, Engine, EngineError, Preference, Report, Request,
    Runtime,
};
use isolyn::wasmtime::{CheckedWasmtimeError, WasmtimeError};
use isolyn::{
    Access, ArtifactKind, CancellationToken, CapturedStream, Interruption, IsolationBoundary,
    Limits, MemoryAccounting, Outcome, Requirement,
};
use serde::Deserialize;
use serde_json::{Map, Value, json};

/// Diagnostic messages are truncated to this many bytes in results.
pub const MAX_MESSAGE_BYTES: usize = 1024;

/// Fixed allowance for everything in a request except the base64 input.
pub const REQUEST_OVERHEAD_BYTES: usize = 16 * 1024;

/// Upper bound for everything in a response except the base64 streams.
pub const RESPONSE_OVERHEAD_BYTES: usize = 8 * 1024;

/// Encoded size of `bytes` raw bytes in padded base64.
pub const fn base64_len(bytes: usize) -> usize {
    bytes.div_ceil(3) * 4
}

/// The largest request body that can carry `max_input` input bytes.
pub const fn max_request_bytes(max_input: usize) -> usize {
    base64_len(max_input) + REQUEST_OVERHEAD_BYTES
}

/// The largest execution response for a combined stream budget. Each stream
/// can be padded separately.
pub const fn max_response_bytes(output_bytes: usize) -> usize {
    base64_len(output_bytes) + 4 + RESPONSE_OVERHEAD_BYTES
}

const RUNTIMES: [(Runtime, &str); 2] =
    [(Runtime::Wasmtime, "wasmtime"), (Runtime::Gvisor, "gvisor")];

pub fn runtime_name(runtime: Runtime) -> &'static str {
    RUNTIMES.iter().find(|(r, _)| *r == runtime).unwrap().1
}

pub fn parse_runtime(name: &str) -> Option<Runtime> {
    RUNTIMES.iter().find(|(_, n)| *n == name).map(|(r, _)| *r)
}

const REQUIREMENTS: [(Requirement, &str, &str); 18] = {
    use Requirement::*;
    [
        (
            Artifact(ArtifactKind::WasiPreview1),
            "artifact",
            "wasi_preview1",
        ),
        (Artifact(ArtifactKind::OciBundle), "artifact", "oci_bundle"),
        (
            Artifact(ArtifactKind::LinuxStaticElf),
            "artifact",
            "linux_static_elf",
        ),
        (
            Isolation(IsolationBoundary::InProcessWasm),
            "isolation",
            "in_process_wasm",
        ),
        (
            Isolation(IsolationBoundary::GvisorSandbox),
            "isolation",
            "gvisor_sandbox",
        ),
        (
            Memory(MemoryAccounting::GuestLinearMemory),
            "memory",
            "guest_linear_memory",
        ),
        (
            Memory(MemoryAccounting::WorkloadCgroupMemory),
            "memory",
            "workload_cgroup_memory",
        ),
        (
            Memory(MemoryAccounting::HostResidentMemory),
            "memory",
            "host_resident_memory",
        ),
        (
            Deadline(Interruption::Cooperative),
            "deadline",
            "cooperative",
        ),
        (
            Deadline(Interruption::SupervisorEnforced),
            "deadline",
            "supervisor_enforced",
        ),
        (
            Cancellation(Interruption::Cooperative),
            "cancellation",
            "cooperative",
        ),
        (
            Cancellation(Interruption::SupervisorEnforced),
            "cancellation",
            "supervisor_enforced",
        ),
        (Network(Access::Denied), "network", "denied"),
        (Network(Access::SandboxLocal), "network", "sandbox_local"),
        (Network(Access::Allowed), "network", "allowed"),
        (HostFilesystem(Access::Denied), "host_filesystem", "denied"),
        (
            HostFilesystem(Access::SandboxLocal),
            "host_filesystem",
            "sandbox_local",
        ),
        (
            HostFilesystem(Access::Allowed),
            "host_filesystem",
            "allowed",
        ),
    ]
};

pub fn requirement_name(requirement: Requirement) -> (&'static str, &'static str) {
    let (_, key, value) = REQUIREMENTS
        .iter()
        .find(|(r, ..)| *r == requirement)
        .unwrap();
    (key, value)
}

/// Exact capability predicates. Each field names one guarantee, so a request
/// cannot state two values for the same guarantee.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    artifact: Option<String>,
    isolation: Option<String>,
    memory: Option<String>,
    deadline: Option<String>,
    cancellation: Option<String>,
    network: Option<String>,
    host_filesystem: Option<String>,
}

impl Requirements {
    pub fn parse(&self) -> Result<Vec<Requirement>, String> {
        [
            ("artifact", &self.artifact),
            ("isolation", &self.isolation),
            ("memory", &self.memory),
            ("deadline", &self.deadline),
            ("cancellation", &self.cancellation),
            ("network", &self.network),
            ("host_filesystem", &self.host_filesystem),
        ]
        .into_iter()
        .filter_map(|(key, value)| value.as_deref().map(|value| (key, value)))
        .map(|(key, value)| {
            REQUIREMENTS
                .iter()
                .find(|(_, k, v)| *k == key && *v == value)
                .map(|(r, ..)| *r)
                .ok_or_else(|| format!("unknown {key} requirement {value:?}"))
        })
        .collect()
    }
}

fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Succeeded => "succeeded",
        Outcome::GuestFailed => "guest_failed",
        Outcome::TimedOut => "timed_out",
        Outcome::Cancelled => "cancelled",
        Outcome::ResourceExhausted => "resource_exhausted",
        Outcome::InfrastructureError => "infrastructure_error",
    }
}

fn status_name(status: CandidateStatus) -> &'static str {
    match status {
        CandidateStatus::Selected => "selected",
        CandidateStatus::LowerPriority => "lower_priority",
        CandidateStatus::ExcludedByPreference => "excluded_by_preference",
        CandidateStatus::DisabledByPolicy => "disabled_by_policy",
        CandidateStatus::NetworkDisabledByPolicy => "network_disabled_by_policy",
        CandidateStatus::HostFilesystemDisabledByPolicy => "host_filesystem_disabled_by_policy",
        CandidateStatus::NoVariant => "no_variant",
        CandidateStatus::Unavailable => "unavailable",
        CandidateStatus::Unsupported(_) => "unsupported",
        CandidateStatus::InvalidLimits => "invalid_limits",
        CandidateStatus::InputTooLarge => "input_too_large",
    }
}

/// Stable error codes. A code with status 200 appears inside an execution
/// result; every other code rejects the request without running the guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    InvalidRequest,
    ConflictingRequirements,
    TooManyRequirements,
    UnknownWorkload,
    NoEligibleRuntime,
    QueueFull,
    AdmissionTimedOut,
    Cancelled,
    RuntimeUnavailable,
    CapacityQuarantined,
    NotFound,
    MethodNotAllowed,
    UnsupportedMediaType,
    PayloadTooLarge,
    RequestTimeout,
    InvalidHost,
    OriginForbidden,
    TooManyConnections,
    ShuttingDown,
    Internal,
    RuntimeError,
    CleanupFailed,
    WorkerQuarantined,
    BackendError,
}

impl Code {
    #[cfg(test)]
    pub const ALL: [Code; 24] = {
        use Code::*;
        [
            InvalidRequest,
            ConflictingRequirements,
            TooManyRequirements,
            UnknownWorkload,
            NoEligibleRuntime,
            QueueFull,
            AdmissionTimedOut,
            Cancelled,
            RuntimeUnavailable,
            CapacityQuarantined,
            NotFound,
            MethodNotAllowed,
            UnsupportedMediaType,
            PayloadTooLarge,
            RequestTimeout,
            InvalidHost,
            OriginForbidden,
            TooManyConnections,
            ShuttingDown,
            Internal,
            RuntimeError,
            CleanupFailed,
            WorkerQuarantined,
            BackendError,
        ]
    };

    pub fn name(self) -> &'static str {
        self.entry().0
    }

    pub fn http_status(self) -> u16 {
        self.entry().1
    }

    fn entry(self) -> (&'static str, u16) {
        use Code::*;
        match self {
            InvalidRequest => ("invalid_request", 400),
            ConflictingRequirements => ("conflicting_requirements", 400),
            TooManyRequirements => ("too_many_requirements", 400),
            UnknownWorkload => ("unknown_workload", 404),
            NoEligibleRuntime => ("no_eligible_runtime", 422),
            QueueFull => ("queue_full", 503),
            AdmissionTimedOut => ("admission_timed_out", 503),
            Cancelled => ("cancelled", 503),
            RuntimeUnavailable => ("runtime_unavailable", 503),
            CapacityQuarantined => ("capacity_quarantined", 503),
            NotFound => ("not_found", 404),
            MethodNotAllowed => ("method_not_allowed", 405),
            UnsupportedMediaType => ("unsupported_media_type", 415),
            PayloadTooLarge => ("payload_too_large", 413),
            RequestTimeout => ("request_timeout", 408),
            InvalidHost => ("invalid_host", 421),
            OriginForbidden => ("origin_forbidden", 403),
            TooManyConnections => ("too_many_connections", 503),
            ShuttingDown => ("shutting_down", 503),
            Internal => ("internal_error", 500),
            RuntimeError => ("runtime_error", 200),
            CleanupFailed => ("cleanup_failed", 200),
            WorkerQuarantined => ("worker_quarantined", 200),
            BackendError => ("backend_error", 200),
        }
    }
}

/// A request refused before any guest code ran.
#[derive(Debug)]
pub struct Rejection {
    pub code: Code,
    pub message: String,
    pub decision: Option<Decision>,
}

impl Rejection {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: bounded(message.into()),
            decision: None,
        }
    }
}

impl From<EngineError> for Rejection {
    fn from(error: EngineError) -> Self {
        let mut decision = None;
        let code = match &error {
            EngineError::ConflictingRequirements(left, right) => {
                let (key, left) = requirement_name(*left);
                let (_, right) = requirement_name(*right);
                return Self::new(
                    Code::ConflictingRequirements,
                    format!("{key} requirement {right:?} conflicts with {left:?}"),
                );
            }
            EngineError::TooManyRequirements => Code::TooManyRequirements,
            EngineError::UnknownWorkload => Code::UnknownWorkload,
            EngineError::NoEligibleRuntime(d) => {
                decision = Some(*d);
                Code::NoEligibleRuntime
            }
            EngineError::QueueFull => Code::QueueFull,
            EngineError::TimedOut => Code::AdmissionTimedOut,
            EngineError::Cancelled => Code::Cancelled,
            EngineError::Unavailable(_) => Code::RuntimeUnavailable,
            EngineError::CapacityQuarantined => Code::CapacityQuarantined,
            EngineError::InvalidPriority
            | EngineError::InvalidWorkload
            | EngineError::DuplicateWorkload
            | EngineError::RegistryFull
            | EngineError::InvalidVariant(_) => Code::Internal,
        };
        let message = match &error {
            EngineError::NoEligibleRuntime(_) => "no runtime satisfies the request".to_owned(),
            _ => error.to_string(),
        };
        Self {
            decision,
            ..Self::new(code, message)
        }
    }
}

impl Rejection {
    /// Like `From<EngineError>`, but a rejection for invalid limits names each
    /// runtime's violated limit and its maximum.
    fn from_engine(error: EngineError, engine: &Engine, limits: Limits) -> Self {
        let mut rejection = Self::from(error);
        if let Some(decision) = &rejection.decision {
            let details: Vec<_> = decision
                .candidates
                .iter()
                .filter(|c| c.status == CandidateStatus::InvalidLimits)
                .flat_map(|c| {
                    limit_violations(engine, c.runtime, limits)
                        .into_iter()
                        .map(move |v| format!("{}: {v}", runtime_name(c.runtime)))
                })
                .collect();
            if !details.is_empty() {
                rejection.message = format!("{}: {}", rejection.message, details.join("; "));
            }
        }
        rejection
    }
}

/// Each limit a runtime rejects, with the largest value it would accept
/// under the operator's ceilings.
pub fn limit_violations(engine: &Engine, runtime: Runtime, limits: Limits) -> Vec<String> {
    let Some(profile) = engine.profile(runtime) else {
        return Vec::new();
    };
    let ceilings = engine.ceilings();
    let mut violations = Vec::new();
    if limits.timeout.is_zero() {
        violations.push("timeout_ms must be positive".to_owned());
    }
    let pairs = [
        (
            "timeout_ms",
            limits.timeout.as_millis(),
            ceilings.timeout.min(profile.limits.timeout).as_millis(),
        ),
        (
            "memory_bytes",
            limits.memory_bytes as u128,
            ceilings.memory_bytes.min(profile.limits.memory_bytes) as u128,
        ),
        (
            "output_bytes",
            limits.output_bytes as u128,
            ceilings.output_bytes.min(profile.limits.output_bytes) as u128,
        ),
    ];
    for (key, value, max) in pairs {
        if value > max {
            violations.push(format!("{key} {value} exceeds {max}"));
        }
    }
    #[cfg(unix)]
    if runtime == Runtime::Gvisor && limits.memory_bytes < isolyn::gvisor::MIN_MEMORY_BYTES {
        violations.push(format!(
            "memory_bytes {} is below {}",
            limits.memory_bytes,
            isolyn::gvisor::MIN_MEMORY_BYTES
        ));
    }
    violations
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionRequest {
    pub workload: String,
    #[serde(default)]
    pub runtime: Option<String>,
    #[serde(default)]
    pub input_base64: String,
    #[serde(default)]
    pub limits: LimitOverrides,
    #[serde(default)]
    pub requirements: Requirements,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitOverrides {
    pub timeout_ms: Option<u64>,
    pub memory_bytes: Option<usize>,
    pub output_bytes: Option<usize>,
}

/// A validated request with owned fields, ready for the engine.
#[derive(Debug)]
pub struct Prepared {
    pub workload: String,
    pub preference: Preference,
    pub input: Vec<u8>,
    pub limits: Limits,
    pub requirements: Vec<Requirement>,
}

impl ExecutionRequest {
    pub fn parse(body: &[u8]) -> Result<Self, Rejection> {
        serde_json::from_slice(body)
            .map_err(|e| Rejection::new(Code::InvalidRequest, e.to_string()))
    }

    /// Omitted limits take the operator defaults. The engine checks every
    /// limit against the operator ceilings and the runtime profile.
    pub fn prepare(self, defaults: Limits) -> Result<Prepared, Rejection> {
        let invalid = |message: String| Rejection::new(Code::InvalidRequest, message);
        let preference = match self.runtime.as_deref() {
            None | Some("auto") => Preference::Auto,
            Some(name) => Preference::Explicit(
                parse_runtime(name).ok_or_else(|| invalid(format!("unknown runtime {name:?}")))?,
            ),
        };
        let input = BASE64
            .decode(&self.input_base64)
            .map_err(|e| invalid(format!("input_base64: {e}")))?;
        let limits = Limits {
            timeout: self
                .limits
                .timeout_ms
                .map_or(defaults.timeout, Duration::from_millis),
            memory_bytes: self.limits.memory_bytes.unwrap_or(defaults.memory_bytes),
            output_bytes: self.limits.output_bytes.unwrap_or(defaults.output_bytes),
        };
        Ok(Prepared {
            workload: self.workload,
            preference,
            input,
            limits,
            requirements: self.requirements.parse().map_err(invalid)?,
        })
    }
}

impl Prepared {
    pub fn select(self, engine: &Engine) -> Result<Decision, Rejection> {
        engine
            .select(&Request {
                workload: &self.workload,
                preference: self.preference,
                input: self.input,
                limits: self.limits,
                requirements: &self.requirements,
                cancellation: None,
            })
            .map_err(|e| Rejection::from_engine(e, engine, self.limits))
    }

    pub fn execute(
        self,
        engine: &Engine,
        cancellation: &CancellationToken,
    ) -> Result<Report, Rejection> {
        engine
            .execute(Request {
                workload: &self.workload,
                preference: self.preference,
                input: self.input,
                limits: self.limits,
                requirements: &self.requirements,
                cancellation: Some(cancellation),
            })
            .map_err(|e| Rejection::from_engine(e, engine, self.limits))
    }
}

/// Process-unique execution identifiers for correlating results and logs.
pub struct Ids {
    prefix: u64,
    next: AtomicU64,
}

impl Ids {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64);
        Self {
            prefix: nanos ^ u64::from(std::process::id()).rotate_left(32),
            next: AtomicU64::new(1),
        }
    }

    pub fn next(&self) -> String {
        format!(
            "{:016x}-{:x}",
            self.prefix,
            self.next.fetch_add(1, Ordering::Relaxed)
        )
    }
}

fn bounded(mut message: String) -> String {
    if message.len() > MAX_MESSAGE_BYTES {
        let mut end = MAX_MESSAGE_BYTES;
        while !message.is_char_boundary(end) {
            end -= 1;
        }
        message.truncate(end);
    }
    message
}

fn micros(duration: Duration) -> u64 {
    u64::try_from(duration.as_micros()).unwrap_or(u64::MAX)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn decision_json(decision: &Decision) -> Value {
    let candidates: Vec<Value> = decision
        .candidates
        .iter()
        .map(|candidate| {
            let mut entry = json!({
                "runtime": runtime_name(candidate.runtime),
                "status": status_name(candidate.status),
            });
            if let CandidateStatus::Unsupported(requirement) = candidate.status {
                let (key, value) = requirement_name(requirement);
                entry["requirement"] = json!({ key: value });
            }
            entry
        })
        .collect();
    json!({
        "selected": decision.selected.map(runtime_name),
        "candidates": candidates,
    })
}

pub fn rejection_json(execution_id: Option<&str>, rejection: &Rejection) -> Value {
    let mut body = json!({
        "error": { "code": rejection.code.name(), "message": rejection.message },
    });
    if let Some(id) = execution_id {
        body["execution_id"] = json!(id);
    }
    if let Some(decision) = &rejection.decision {
        body["decision"] = decision_json(decision);
    }
    body
}

fn error_json(code: Code, message: String) -> Value {
    json!({ "code": code.name(), "message": bounded(message) })
}

fn backend_error(error: &BackendError) -> (Code, Option<Outcome>) {
    match error {
        BackendError::Wasmtime(CheckedWasmtimeError::Execution(WasmtimeError::CleanupFailed {
            original,
        })) => (Code::CleanupFailed, Some(*original)),
        #[cfg(unix)]
        BackendError::Gvisor(isolyn::gvisor::GvisorError::CleanupFailed { original, .. }) => {
            (Code::CleanupFailed, Some(*original))
        }
        #[cfg(unix)]
        BackendError::Gvisor(isolyn::gvisor::GvisorError::Quarantined) => {
            (Code::WorkerQuarantined, None)
        }
        _ => (Code::BackendError, None),
    }
}

pub fn report_json(execution_id: &str, workload: &str, report: &Report) -> Value {
    let mut body = Map::new();
    body.insert("execution_id".into(), json!(execution_id));
    body.insert("workload".into(), json!(workload));
    body.insert("decision".into(), decision_json(&report.decision));
    body.insert(
        "admission_us".into(),
        json!(micros(report.admission_elapsed)),
    );
    body.insert("outcome".into(), json!(outcome_name(report.outcome())));
    // Both backends report exhaustion only when the memory limit is reached:
    // Wasmtime's linear-memory limiter and gVisor's workload-cgroup OOM count.
    if report.outcome() == Outcome::ResourceExhausted {
        body.insert("exhausted_limit".into(), json!("memory_bytes"));
    }
    let execution = match &report.execution {
        Ok(execution) => execution,
        Err(error) => {
            let (code, original) = backend_error(error);
            if let Some(original) = original {
                body.insert("original_outcome".into(), json!(outcome_name(original)));
            }
            body.insert("error".into(), error_json(code, error.to_string()));
            return Value::Object(body);
        }
    };
    body.insert(
        "artifact_sha256".into(),
        json!(hex(&execution.artifact_digest())),
    );
    if let Some(code) = execution.exit_code() {
        body.insert("exit_code".into(), json!(code));
    }
    insert_stream(&mut body, "stdout", execution.stdout());
    insert_stream(&mut body, "stderr", execution.stderr());
    body.insert("elapsed_us".into(), json!(micros(execution.elapsed())));
    if let Some(diagnostic) = execution.diagnostic() {
        body.insert(
            "error".into(),
            error_json(Code::RuntimeError, diagnostic.to_string()),
        );
    }
    Value::Object(body)
}

fn insert_stream(body: &mut Map<String, Value>, name: &str, stream: &CapturedStream) {
    body.insert(
        format!("{name}_base64"),
        json!(BASE64.encode(&stream.bytes)),
    );
    body.insert(format!("{name}_truncated"), json!(stream.truncated));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requirement_names_are_unique_and_round_trip() {
        for (i, (requirement, key, value)) in REQUIREMENTS.iter().enumerate() {
            assert_eq!(requirement_name(*requirement), (*key, *value));
            for (other, k, v) in &REQUIREMENTS[i + 1..] {
                assert_ne!(requirement, other);
                assert_ne!((key, value), (k, v));
            }
        }
    }

    #[test]
    fn error_codes_are_unique_and_classified() {
        for (i, code) in Code::ALL.iter().enumerate() {
            assert!(
                Code::ALL[i + 1..]
                    .iter()
                    .all(|other| other.name() != code.name())
            );
            assert!(matches!(code.http_status(), 200 | 400..=599));
        }
    }

    #[test]
    fn request_parsing_is_strict() {
        let defaults = Limits::default();
        for body in [
            &br#"{"workload":"echo","extra":1}"#[..],
            br#"{"workload":"echo","limits":{"timeout":1}}"#,
            br#"{"workload":"echo","requirements":{"gpu":"yes"}}"#,
            br#"{"workload":"echo","workload":"other"}"#,
            br#"{"workload":"echo","requirements":{"network":"denied","network":"denied"}}"#,
            br#"{"input_base64":""}"#,
            b"[]",
        ] {
            let error = ExecutionRequest::parse(body).unwrap_err();
            assert_eq!(error.code, Code::InvalidRequest, "{error:?}");
        }
        for (body, message) in [
            (
                &br#"{"workload":"echo","input_base64":"aGk"}"#[..],
                "input_base64",
            ),
            (
                br#"{"workload":"echo","input_base64":"aG k="}"#,
                "input_base64",
            ),
            (
                br#"{"workload":"echo","input_base64":"aGl="}"#,
                "input_base64",
            ),
            (br#"{"workload":"echo","runtime":"docker"}"#, "runtime"),
            (
                br#"{"workload":"echo","requirements":{"network":"open"}}"#,
                "network",
            ),
        ] {
            let error = ExecutionRequest::parse(body)
                .unwrap()
                .prepare(defaults)
                .unwrap_err();
            assert_eq!(error.code, Code::InvalidRequest);
            assert!(error.message.contains(message), "{error:?}");
        }
    }

    #[test]
    fn request_defaults_and_overrides_map_to_engine_types() {
        let defaults = Limits {
            timeout: Duration::from_secs(2),
            memory_bytes: 1 << 20,
            output_bytes: 100,
        };
        let prepared = ExecutionRequest::parse(
            br#"{"workload":"echo","runtime":"gvisor","input_base64":"aGk=",
                "limits":{"timeout_ms":250},
                "requirements":{"network":"denied","isolation":"gvisor_sandbox"}}"#,
        )
        .unwrap()
        .prepare(defaults)
        .unwrap();
        assert_eq!(prepared.preference, Preference::Explicit(Runtime::Gvisor));
        assert_eq!(prepared.input, b"hi");
        assert_eq!(prepared.limits.timeout, Duration::from_millis(250));
        assert_eq!(prepared.limits.memory_bytes, 1 << 20);
        assert_eq!(prepared.limits.output_bytes, 100);
        assert_eq!(
            prepared.requirements,
            [
                Requirement::Isolation(IsolationBoundary::GvisorSandbox),
                Requirement::Network(Access::Denied),
            ]
        );
        let auto = ExecutionRequest::parse(br#"{"workload":"echo","runtime":"auto"}"#)
            .unwrap()
            .prepare(defaults)
            .unwrap();
        assert_eq!(auto.preference, Preference::Auto);
        assert!(auto.input.is_empty());
    }

    #[test]
    fn size_bounds_include_base64_expansion() {
        assert_eq!(base64_len(0), 0);
        assert_eq!(base64_len(1), 4);
        assert_eq!(base64_len(3), 4);
        assert_eq!(base64_len(4), 8);
        assert_eq!(
            max_request_bytes(isolyn::MAX_INPUT_BYTES),
            1_398_104 + REQUEST_OVERHEAD_BYTES
        );
        // Two separately padded streams sharing a 64 KiB budget.
        let split = BASE64.encode(vec![0; 32_768]).len() + BASE64.encode(vec![0; 32_768]).len();
        assert!(split <= base64_len(65_536) + 4);
    }

    #[test]
    fn published_schema_lists_every_wire_name() {
        let schema: Value =
            serde_json::from_str(include_str!("../../docs/api/isolyn-v1.schema.json")).unwrap();
        let defs = &schema["$defs"];
        let names = |value: &Value| -> Vec<String> {
            value["enum"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect()
        };
        assert_eq!(names(&defs["ErrorCode"]), Code::ALL.map(Code::name));
        assert_eq!(names(&defs["Runtime"]), RUNTIMES.map(|(_, name)| name));
        let outcomes = [
            Outcome::Succeeded,
            Outcome::GuestFailed,
            Outcome::TimedOut,
            Outcome::Cancelled,
            Outcome::ResourceExhausted,
            Outcome::InfrastructureError,
        ];
        assert_eq!(names(&defs["Outcome"]), outcomes.map(outcome_name));
        let statuses = [
            CandidateStatus::Selected,
            CandidateStatus::LowerPriority,
            CandidateStatus::ExcludedByPreference,
            CandidateStatus::DisabledByPolicy,
            CandidateStatus::NetworkDisabledByPolicy,
            CandidateStatus::HostFilesystemDisabledByPolicy,
            CandidateStatus::NoVariant,
            CandidateStatus::Unavailable,
            CandidateStatus::Unsupported(Requirement::Network(Access::Denied)),
            CandidateStatus::InvalidLimits,
            CandidateStatus::InputTooLarge,
        ];
        assert_eq!(names(&defs["CandidateStatus"]), statuses.map(status_name));
        let properties = defs["Requirements"]["properties"].as_object().unwrap();
        let mut listed = 0;
        for (key, values) in properties {
            for value in names(values) {
                assert!(
                    REQUIREMENTS.iter().any(|(_, k, v)| k == key && *v == value),
                    "{key} = {value}"
                );
                listed += 1;
            }
        }
        assert_eq!(listed, REQUIREMENTS.len());
    }

    #[test]
    fn messages_are_truncated_on_character_boundaries() {
        let message = bounded("é".repeat(MAX_MESSAGE_BYTES));
        assert!(message.len() <= MAX_MESSAGE_BYTES);
        assert!(message.chars().all(|c| c == 'é'));
    }

    /// Byte-level mutations of valid requests never panic, and every failure
    /// is an invalid_request with a bounded message.
    #[test]
    fn mutated_request_bodies_fail_only_as_invalid_requests() {
        const SEEDS: [&[u8]; 4] = [
            br#"{"workload":"echo"}"#,
            br#"{"workload":"echo","runtime":"wasmtime","input_base64":"aGVsbG8=","limits":{"timeout_ms":500,"memory_bytes":1048576,"output_bytes":64}}"#,
            br#"{"workload":"spin","runtime":"auto","requirements":{"network":"denied","host_filesystem":"denied","isolation":"gvisor_sandbox"}}"#,
            br#"{"workload":"e","limits":{},"requirements":{}}"#,
        ];
        const STRUCTURE: &[u8] = b"{}[]\":,0123456789-+.eE \t\n\\uatrfnl\x00\xff";
        let defaults = Limits {
            timeout: Duration::from_millis(1_000),
            memory_bytes: 16 << 20,
            output_bytes: 4_096,
        };
        let mut accepted = 0;
        crate::test_rng::for_each_seed(
            "mutated_request_bodies_fail_only_as_invalid_requests",
            |rng| {
                for _ in 0..3_000 {
                    let mut body = rng.pick(&SEEDS).to_vec();
                    for _ in 0..1 + rng.below(4) {
                        let at = rng.below(body.len() + 1);
                        match rng.below(5) {
                            0 if at < body.len() => body[at] = *rng.pick(STRUCTURE),
                            1 if at < body.len() => body[at] = rng.next_u64() as u8,
                            2 if at < body.len() => {
                                body.remove(at);
                            }
                            3 => {
                                let start = rng.below(body.len());
                                let piece = body[start..(start + 1 + rng.below(8)).min(body.len())]
                                    .to_vec();
                                body.splice(at..at, piece);
                            }
                            _ => body.insert(at, *rng.pick(STRUCTURE)),
                        }
                    }
                    let result = ExecutionRequest::parse(&body)
                        .and_then(|request| request.prepare(defaults));
                    match result {
                        Ok(_) => accepted += 1,
                        Err(rejection) => {
                            assert_eq!(
                                rejection.code,
                                Code::InvalidRequest,
                                "{}",
                                String::from_utf8_lossy(&body)
                            );
                            assert!(bounded(rejection.message).len() <= MAX_MESSAGE_BYTES);
                        }
                    }
                }
            },
        );
        // Coverage across all seeds, so an unlucky extra seed cannot fail it.
        assert!(accepted > 0, "no mutant was accepted");
    }

    #[test]
    fn exhausted_results_name_the_memory_limit() {
        use isolyn::engine::{Candidate, CompletedExecution};

        let decision = Decision {
            selected: Some(Runtime::Wasmtime),
            candidates: [
                Candidate {
                    runtime: Runtime::Wasmtime,
                    status: CandidateStatus::Selected,
                },
                Candidate {
                    runtime: Runtime::Gvisor,
                    status: CandidateStatus::Unavailable,
                },
            ],
        };
        let report = |outcome| Report {
            decision,
            admission_elapsed: Duration::ZERO,
            execution: Ok(CompletedExecution::Wasmtime(
                isolyn::wasmtime::WasmExecution {
                    artifact_digest: [0; 32],
                    outcome,
                    exit_code: None,
                    stdout: CapturedStream::default(),
                    stderr: CapturedStream::default(),
                    elapsed: Duration::from_millis(1),
                    infrastructure_error: None,
                },
            )),
        };
        let exhausted = report_json("id", "w", &report(Outcome::ResourceExhausted));
        assert_eq!(exhausted["outcome"], "resource_exhausted");
        assert_eq!(exhausted["exhausted_limit"], "memory_bytes");
        let timed_out = report_json("id", "w", &report(Outcome::TimedOut));
        assert!(timed_out.get("exhausted_limit").is_none());
    }
}
