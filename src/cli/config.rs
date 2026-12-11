//! Operator configuration. Every artifact is read, verified and prepared in
//! every worker before the service accepts a request. Any failure aborts
//! startup; there is no partial configuration.

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::net::SocketAddr;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::Duration;

use isolyn::engine::{Engine, Policy, Runtime, Variant, Worker};
use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{
    BackendCapabilities, Limits, MAX_ARTIFACT_BYTES, MAX_ARTIFACT_NAME_BYTES, MAX_INPUT_BYTES,
    MAX_REGISTERED_ARTIFACTS, Sha256Digest,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::wire::{Requirements, hex, parse_runtime, runtime_name};

pub const MAX_CONFIG_BYTES: u64 = 1024 * 1024;
pub const MAX_WASMTIME_WORKERS: usize = 64;
pub const MAX_GVISOR_WORKERS: usize = 16;
pub const MAX_IN_FLIGHT: usize = 256;
pub const MAX_QUEUED: usize = 4096;
pub const MAX_CONNECTIONS: usize = 256;
pub const MAX_SERVICE_TIMEOUT_MS: u64 = 60_000;
/// Each worker holds its own prepared copy of every artifact for its runtime.
/// This bounds the sum over runtimes of workers times artifact bytes.
pub const MAX_PREPARED_BYTES: u64 = 256 * 1024 * 1024;
pub const DEFAULT_LISTEN: &str = "127.0.0.1:7340";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    policy: PolicyFile,
    admission: AdmissionFile,
    limits: LimitsFile,
    defaults: Option<LimitsFile>,
    wasmtime: Option<WasmtimeFile>,
    gvisor: Option<GvisorFile>,
    #[serde(default)]
    service: ServiceFile,
    #[serde(default)]
    artifacts: Vec<ArtifactFile>,
    #[serde(default)]
    workloads: Vec<WorkloadFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyFile {
    priority: Vec<String>,
    #[serde(default)]
    allow_sandbox_loopback: bool,
    #[serde(default)]
    requirements: Requirements,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AdmissionFile {
    max_in_flight: usize,
    max_queued: usize,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct LimitsFile {
    timeout_ms: u64,
    memory_bytes: usize,
    output_bytes: usize,
}

impl From<LimitsFile> for Limits {
    fn from(file: LimitsFile) -> Self {
        Self {
            timeout: Duration::from_millis(file.timeout_ms),
            memory_bytes: file.memory_bytes,
            output_bytes: file.output_bytes,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WasmtimeFile {
    workers: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(not(unix), allow(dead_code))]
struct GvisorFile {
    workers: usize,
    runsc_dir: PathBuf,
    scratch: PathBuf,
    cgroup_parent: PathBuf,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, default)]
struct ServiceFile {
    listen: String,
    max_connections: usize,
    header_timeout_ms: u64,
    body_timeout_ms: u64,
}

impl Default for ServiceFile {
    fn default() -> Self {
        Self {
            listen: DEFAULT_LISTEN.to_owned(),
            max_connections: 64,
            header_timeout_ms: 5_000,
            body_timeout_ms: 10_000,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ArtifactFile {
    name: String,
    runtime: String,
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkloadFile {
    name: String,
    variants: Vec<String>,
}

pub struct ServiceSettings {
    pub listen: SocketAddr,
    pub max_connections: usize,
    pub header_timeout: Duration,
    pub body_timeout: Duration,
}

pub struct WorkloadInfo {
    pub name: String,
    pub variants: Vec<(Runtime, String, Sha256Digest)>,
}

pub struct Config {
    pub engine: Engine,
    pub workloads: Vec<WorkloadInfo>,
    pub defaults: Limits,
    pub ceilings: Limits,
    pub service: ServiceSettings,
    /// Admitted plus queued executions the engine can hold at once.
    pub execution_slots: usize,
    pub runtimes: Vec<(Runtime, usize, BackendCapabilities)>,
}

impl Config {
    /// The largest input any configured runtime accepts.
    pub fn max_input_bytes(&self) -> usize {
        self.runtimes
            .iter()
            .map(|(_, _, profile)| profile.max_input_bytes)
            .max()
            .unwrap_or(MAX_INPUT_BYTES)
    }
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let metadata = file
        .metadata()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("{}: not a regular file", path.display()));
    }
    if metadata.len() > limit {
        return Err(format!("{}: larger than {limit} bytes", path.display()));
    }
    let mut bytes = Vec::with_capacity(metadata.len() as usize);
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() as u64 > limit {
        return Err(format!("{}: larger than {limit} bytes", path.display()));
    }
    Ok(bytes)
}

fn parse_digest(name: &str, hex: &str) -> Result<Sha256Digest, String> {
    let invalid = || format!("artifact {name}: sha256 must be 64 lowercase hex digits");
    if hex.len() != 64 {
        return Err(invalid());
    }
    let mut digest = [0; 32];
    for (byte, pair) in digest.iter_mut().zip(hex.as_bytes().chunks(2)) {
        let pair = std::str::from_utf8(pair).map_err(|_| invalid())?;
        if pair
            .bytes()
            .any(|b| !matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return Err(invalid());
        }
        *byte = u8::from_str_radix(pair, 16).map_err(|_| invalid())?;
    }
    Ok(digest)
}

fn check_range<T: PartialOrd + std::fmt::Display>(
    name: &str,
    value: T,
    min: T,
    max: T,
) -> Result<(), String> {
    if value < min || value > max {
        return Err(format!("{name} must be between {min} and {max}"));
    }
    Ok(())
}

/// How many workers to create. Every check applies either way, so a
/// configuration `run` accepts is one `serve` accepts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Workers {
    /// The configured count, for `check` and `serve`.
    Configured,
    /// One per runtime, for a single in-process execution.
    One,
}

pub fn load(path: &Path, workers: Workers) -> Result<Config, String> {
    let bytes = read_bounded(path, MAX_CONFIG_BYTES)?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|_| format!("{}: configuration is not UTF-8", path.display()))?;
    let file: ConfigFile = toml::from_str(text).map_err(|e| format!("{}: {e}", path.display()))?;
    let base = path.parent().unwrap_or(Path::new("."));
    build(file, base, workers)
}

struct LoadedArtifact {
    name: String,
    runtime: Runtime,
    bytes: Vec<u8>,
    digest: Sha256Digest,
}

fn build(file: ConfigFile, base: &Path, create: Workers) -> Result<Config, String> {
    let admission = &file.admission;
    check_range(
        "admission.max_in_flight",
        admission.max_in_flight,
        1,
        MAX_IN_FLIGHT,
    )?;
    check_range("admission.max_queued", admission.max_queued, 0, MAX_QUEUED)?;
    let service = &file.service;
    check_range(
        "service.max_connections",
        service.max_connections,
        1,
        MAX_CONNECTIONS,
    )?;
    check_range(
        "service.header_timeout_ms",
        service.header_timeout_ms,
        1,
        MAX_SERVICE_TIMEOUT_MS,
    )?;
    check_range(
        "service.body_timeout_ms",
        service.body_timeout_ms,
        1,
        MAX_SERVICE_TIMEOUT_MS,
    )?;
    let listen: SocketAddr = service.listen.parse().map_err(|_| {
        format!(
            "service.listen {:?} is not an IP address and port",
            service.listen
        )
    })?;
    if !listen.ip().is_loopback() {
        return Err(format!(
            "service.listen {listen} is not a loopback address; remote exposure is not supported"
        ));
    }

    let ceilings = Limits::from(file.limits);
    let defaults = file.defaults.map_or(ceilings, Limits::from);
    if ceilings.timeout.is_zero() || defaults.timeout.is_zero() {
        return Err("limits.timeout_ms and defaults.timeout_ms must be positive".to_owned());
    }
    if defaults.timeout > ceilings.timeout
        || defaults.memory_bytes > ceilings.memory_bytes
        || defaults.output_bytes > ceilings.output_bytes
    {
        return Err("defaults must not exceed limits".to_owned());
    }

    let priority = file
        .policy
        .priority
        .iter()
        .map(|name| {
            parse_runtime(name).ok_or_else(|| format!("policy.priority: unknown runtime {name:?}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let requirements = file
        .policy
        .requirements
        .parse()
        .map_err(|e| format!("policy.requirements: {e}"))?;
    let policy = Policy::new(
        &priority,
        &requirements,
        ceilings,
        file.policy.allow_sandbox_loopback,
    )
    .map_err(|e| format!("policy: {e}"))?;

    let workers = [
        file.wasmtime.as_ref().map(|w| w.workers),
        file.gvisor.as_ref().map(|g| g.workers),
    ];
    if let Some(count) = workers[0] {
        check_range("wasmtime.workers", count, 1, MAX_WASMTIME_WORKERS)?;
    }
    if let Some(count) = workers[1] {
        check_range("gvisor.workers", count, 1, MAX_GVISOR_WORKERS)?;
    }
    let worker_count = |runtime| workers[runtime_index(runtime)].unwrap_or(0);

    // Validate names, references and sizes before reading any artifact.
    let mut names = HashSet::new();
    let mut parsed = Vec::new();
    let mut per_runtime = [(0usize, 0u64); 2];
    let mut prepared_bytes = 0u64;
    for artifact in &file.artifacts {
        if artifact.name.is_empty() || artifact.name.len() > MAX_ARTIFACT_NAME_BYTES {
            return Err(format!(
                "artifact name {:?} has an invalid length",
                artifact.name
            ));
        }
        if !names.insert(artifact.name.as_str()) {
            return Err(format!("artifact {} is declared twice", artifact.name));
        }
        let runtime = parse_runtime(&artifact.runtime).ok_or_else(|| {
            format!(
                "artifact {}: unknown runtime {:?}",
                artifact.name, artifact.runtime
            )
        })?;
        let index = runtime_index(runtime);
        if workers[index].is_none() {
            return Err(format!(
                "artifact {} needs a [{}] section",
                artifact.name,
                runtime_name(runtime)
            ));
        }
        let path = base.join(&artifact.path);
        let size = std::fs::metadata(&path)
            .map_err(|e| format!("artifact {}: {}: {e}", artifact.name, path.display()))?
            .len();
        if size > MAX_ARTIFACT_BYTES as u64 {
            return Err(format!(
                "artifact {} exceeds {MAX_ARTIFACT_BYTES} bytes",
                artifact.name
            ));
        }
        per_runtime[index].0 += 1;
        per_runtime[index].1 += size;
        if per_runtime[index].0 > MAX_REGISTERED_ARTIFACTS {
            return Err(format!(
                "more than {MAX_REGISTERED_ARTIFACTS} {} artifacts",
                runtime_name(runtime)
            ));
        }
        prepared_bytes += size * worker_count(runtime) as u64;
        if prepared_bytes > MAX_PREPARED_BYTES {
            return Err(format!(
                "workers times artifact bytes exceeds {MAX_PREPARED_BYTES} bytes"
            ));
        }
        parsed.push((
            artifact,
            runtime,
            path,
            parse_digest(&artifact.name, &artifact.sha256)?,
        ));
    }

    if file.workloads.len() > MAX_REGISTERED_ARTIFACTS {
        return Err(format!("more than {MAX_REGISTERED_ARTIFACTS} workloads"));
    }
    let mut used = HashSet::new();
    let mut workload_names = HashSet::new();
    for workload in &file.workloads {
        if !workload_names.insert(workload.name.as_str()) {
            return Err(format!("workload {} is declared twice", workload.name));
        }
        for variant in &workload.variants {
            if !names.contains(variant.as_str()) {
                return Err(format!(
                    "workload {}: unknown artifact {variant}",
                    workload.name
                ));
            }
            used.insert(variant.as_str());
        }
    }
    if let Some(unused) = names.iter().find(|name| !used.contains(*name)) {
        return Err(format!("artifact {unused} is not used by any workload"));
    }

    let mut artifacts = Vec::new();
    for (artifact, runtime, path, digest) in parsed {
        let bytes = read_bounded(&path, MAX_ARTIFACT_BYTES as u64)
            .map_err(|e| format!("artifact {}: {e}", artifact.name))?;
        if Sha256Digest::from(Sha256::digest(&bytes)) != digest {
            return Err(format!(
                "artifact {}: sha256 digest mismatch",
                artifact.name
            ));
        }
        artifacts.push(LoadedArtifact {
            name: artifact.name.clone(),
            runtime,
            bytes,
            digest,
        });
    }

    let mut pool = Vec::new();
    let mut runtimes = Vec::new();
    let created = |count: usize| match create {
        Workers::Configured => count,
        Workers::One => count.min(1),
    };
    if let Some(count) = workers[0] {
        for _ in 0..created(count) {
            let mut executor =
                WasmtimeExecutor::new().map_err(|e| format!("wasmtime worker: {e}"))?;
            for artifact in artifacts.iter().filter(|a| a.runtime == Runtime::Wasmtime) {
                executor
                    .register(&artifact.name, &artifact.bytes, artifact.digest)
                    .map_err(|e| format!("artifact {}: {e}", artifact.name))?;
            }
            if runtimes.is_empty() {
                runtimes.push((Runtime::Wasmtime, count, *executor.capabilities()));
            }
            pool.push(Worker::Wasmtime(executor));
        }
    }
    if let Some(gvisor) = &file.gvisor {
        add_gvisor_workers(
            gvisor,
            created(gvisor.workers),
            &artifacts,
            &mut pool,
            &mut runtimes,
        )?;
    }

    let max_in_flight = NonZeroUsize::new(admission.max_in_flight).expect("checked above");
    let mut engine = Engine::new(policy, pool, max_in_flight, admission.max_queued);
    check_runtime_limits(&engine, &runtimes, defaults)?;
    let mut workloads = Vec::new();
    for workload in &file.workloads {
        let variants: Vec<_> = workload
            .variants
            .iter()
            .map(|name| {
                let artifact = artifacts.iter().find(|a| &a.name == name).unwrap();
                (artifact.runtime, artifact.name.clone(), artifact.digest)
            })
            .collect();
        let bindings: Vec<_> = variants
            .iter()
            .map(|(runtime, artifact, digest)| Variant {
                runtime: *runtime,
                artifact,
                digest: *digest,
            })
            .collect();
        engine
            .register_workload(&workload.name, &bindings)
            .map_err(|e| format!("workload {}: {e}", workload.name))?;
        workloads.push(WorkloadInfo {
            name: workload.name.clone(),
            variants,
        });
    }

    Ok(Config {
        engine,
        workloads,
        defaults,
        ceilings,
        service: ServiceSettings {
            listen,
            max_connections: service.max_connections,
            header_timeout: Duration::from_millis(service.header_timeout_ms),
            body_timeout: Duration::from_millis(service.body_timeout_ms),
        },
        execution_slots: admission.max_in_flight + admission.max_queued,
        runtimes,
    })
}

/// Every ceiling must be usable by at least one configured runtime, and the
/// defaults by every configured runtime. Otherwise some requests that the
/// configuration appears to allow could never run.
fn check_runtime_limits(
    engine: &Engine,
    runtimes: &[(Runtime, usize, BackendCapabilities)],
    defaults: Limits,
) -> Result<(), String> {
    let ceilings = engine.ceilings();
    let profiles = runtimes.iter().map(|(_, _, profile)| profile.limits);
    let largest = Limits {
        timeout: profiles
            .clone()
            .map(|l| l.timeout)
            .max()
            .unwrap_or_default(),
        memory_bytes: profiles.clone().map(|l| l.memory_bytes).max().unwrap_or(0),
        output_bytes: profiles.map(|l| l.output_bytes).max().unwrap_or(0),
    };
    for (key, ceiling, max) in [
        (
            "timeout_ms",
            ceilings.timeout.as_millis(),
            largest.timeout.as_millis(),
        ),
        (
            "memory_bytes",
            ceilings.memory_bytes as u128,
            largest.memory_bytes as u128,
        ),
        (
            "output_bytes",
            ceilings.output_bytes as u128,
            largest.output_bytes as u128,
        ),
    ] {
        if ceiling > max {
            return Err(format!(
                "limits.{key} {ceiling} exceeds the largest runtime maximum {max}"
            ));
        }
    }
    for (runtime, _, _) in runtimes {
        let violations = super::wire::limit_violations(engine, *runtime, defaults);
        if !violations.is_empty() {
            return Err(format!(
                "defaults are not accepted by {}: {}",
                runtime_name(*runtime),
                violations.join("; ")
            ));
        }
    }
    Ok(())
}

pub fn workloads_json(config: &Config) -> serde_json::Value {
    let workloads: Vec<_> = config
        .workloads
        .iter()
        .map(|workload| {
            let variants: Vec<_> = workload
                .variants
                .iter()
                .map(|(runtime, artifact, digest)| {
                    serde_json::json!({
                        "runtime": runtime_name(*runtime),
                        "artifact": artifact,
                        "sha256": hex(digest),
                    })
                })
                .collect();
            serde_json::json!({ "name": workload.name, "variants": variants })
        })
        .collect();
    serde_json::json!({ "workloads": workloads })
}

fn runtime_index(runtime: Runtime) -> usize {
    match runtime {
        Runtime::Wasmtime => 0,
        Runtime::Gvisor => 1,
    }
}

#[cfg(unix)]
fn add_gvisor_workers(
    gvisor: &GvisorFile,
    created: usize,
    artifacts: &[LoadedArtifact],
    pool: &mut Vec<Worker>,
    runtimes: &mut Vec<(Runtime, usize, BackendCapabilities)>,
) -> Result<(), String> {
    use isolyn::gvisor::GvisorExecutor;

    for i in 0..created {
        let mut executor =
            GvisorExecutor::open(&gvisor.runsc_dir, &gvisor.scratch, &gvisor.cgroup_parent)
                .map_err(|e| format!("gvisor worker: {e}"))?;
        for artifact in artifacts.iter().filter(|a| a.runtime == Runtime::Gvisor) {
            executor
                .register(&artifact.name, &artifact.bytes, artifact.digest)
                .map_err(|e| format!("artifact {}: {e}", artifact.name))?;
        }
        if i == 0 {
            runtimes.push((Runtime::Gvisor, gvisor.workers, *executor.capabilities()));
        }
        pool.push(Worker::Gvisor(executor));
    }
    Ok(())
}

#[cfg(not(unix))]
fn add_gvisor_workers(
    _: &GvisorFile,
    _: usize,
    _: &[LoadedArtifact],
    _: &mut Vec<Worker>,
    _: &mut Vec<(Runtime, usize, BackendCapabilities)>,
) -> Result<(), String> {
    Err("the gvisor runtime requires a Linux AMD64 worker".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digests_must_be_canonical_hex() {
        let digest = parse_digest("a", &"0f".repeat(32)).unwrap();
        assert_eq!(digest, [0x0f; 32]);
        for bad in [
            "0F".repeat(32),
            "0f".repeat(31),
            "+f".repeat(32),
            "é".repeat(32),
        ] {
            assert!(parse_digest("a", &bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn single_execution_creates_one_worker_per_runtime_after_every_check() {
        let dir = tempfile::tempdir().unwrap();
        let wasm = wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap();
        std::fs::write(dir.path().join("echo.wasm"), &wasm).unwrap();
        let config = |workers: usize| {
            format!(
                "[policy]\npriority = [\"wasmtime\"]\n\n[admission]\nmax_in_flight = 4\nmax_queued = 0\n\n\
                 [limits]\ntimeout_ms = 1000\nmemory_bytes = 16777216\noutput_bytes = 1024\n\n\
                 [wasmtime]\nworkers = {workers}\n\n[[artifacts]]\nname = \"echo\"\nruntime = \"wasmtime\"\n\
                 path = \"echo.wasm\"\nsha256 = \"{}\"\n\n[[workloads]]\nname = \"echo\"\nvariants = [\"echo\"]\n",
                hex(&Sha256::digest(&wasm))
            )
        };
        let path = dir.path().join("isolyn.toml");
        std::fs::write(&path, config(4)).unwrap();
        let all = load(&path, Workers::Configured).unwrap();
        assert_eq!(all.engine.capacity().healthy, [4, 0]);
        let one = load(&path, Workers::One).unwrap();
        assert_eq!(one.engine.capacity().healthy, [1, 0]);
        assert_eq!(
            one.runtimes[0].1, 4,
            "check output still reports the configuration"
        );

        // Limits on the configured worker count still apply to a single run.
        std::fs::write(&path, config(65)).unwrap();
        let Err(message) = load(&path, Workers::One) else {
            panic!("65 workers accepted");
        };
        assert!(message.contains("wasmtime.workers"), "{message}");
    }

    /// Byte-level mutations of a valid configuration never panic. Every
    /// configuration that loads still listens on loopback, keeps defaults
    /// within ceilings and ceilings within the runtime profile.
    #[test]
    fn mutated_configurations_fail_cleanly_or_keep_every_bound() {
        let dir = tempfile::tempdir().unwrap();
        let wasm = wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap();
        std::fs::write(dir.path().join("echo.wasm"), &wasm).unwrap();
        let valid = format!(
            "[policy]\npriority = [\"wasmtime\"]\nrequirements = {{ network = \"denied\" }}\n\n\
             [admission]\nmax_in_flight = 2\nmax_queued = 1\n\n\
             [limits]\ntimeout_ms = 1000\nmemory_bytes = 16777216\noutput_bytes = 1024\n\n\
             [defaults]\ntimeout_ms = 500\nmemory_bytes = 8388608\noutput_bytes = 512\n\n\
             [wasmtime]\nworkers = 2\n\n[service]\nlisten = \"127.0.0.1:7340\"\nmax_connections = 8\n\n\
             [[artifacts]]\nname = \"echo\"\nruntime = \"wasmtime\"\npath = \"echo.wasm\"\nsha256 = \"{}\"\n\n\
             [[workloads]]\nname = \"echo\"\nvariants = [\"echo\"]\n",
            hex(&Sha256::digest(&wasm))
        );
        let path = dir.path().join("isolyn.toml");
        std::fs::write(&path, &valid).unwrap();
        load(&path, Workers::One).unwrap();

        const STRUCTURE: &[u8] = b"[]{}=\",.#\n 0123456789-_ae";
        let mut accepted = 0;
        crate::test_rng::for_each_seed(
            "mutated_configurations_fail_cleanly_or_keep_every_bound",
            |rng| {
                for _ in 0..300 {
                    let mut text = valid.clone().into_bytes();
                    for _ in 0..1 + rng.below(3) {
                        let at = rng.below(text.len());
                        match rng.below(4) {
                            0 => text[at] = *rng.pick(STRUCTURE),
                            1 => text[at] = rng.next_u64() as u8,
                            2 => {
                                text.remove(at);
                            }
                            _ => text.insert(at, *rng.pick(STRUCTURE)),
                        }
                    }
                    std::fs::write(&path, &text).unwrap();
                    match load(&path, Workers::One) {
                        Ok(config) => {
                            accepted += 1;
                            let context = String::from_utf8_lossy(&text);
                            let profile = config.runtimes[0].2.limits;
                            assert!(config.service.listen.ip().is_loopback(), "{context}");
                            for (default, ceiling, most) in [
                                (
                                    config.defaults.timeout.as_millis(),
                                    config.ceilings.timeout.as_millis(),
                                    profile.timeout.as_millis(),
                                ),
                                (
                                    config.defaults.memory_bytes as u128,
                                    config.ceilings.memory_bytes as u128,
                                    profile.memory_bytes as u128,
                                ),
                                (
                                    config.defaults.output_bytes as u128,
                                    config.ceilings.output_bytes as u128,
                                    profile.output_bytes as u128,
                                ),
                            ] {
                                assert!(default <= ceiling && ceiling <= most, "{context}");
                            }
                            assert_eq!(config.engine.capacity().healthy, [1, 0], "{context}");
                        }
                        Err(message) => assert!(!message.is_empty()),
                    }
                }
            },
        );
        // Coverage across all seeds, so an unlucky extra seed cannot fail it.
        assert!(accepted > 0, "no mutant was accepted");
    }
}
