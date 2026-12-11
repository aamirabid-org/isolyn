//! Cross-interface conformance and HTTP service boundary tests. Each case runs
//! through the library engine, `isolyn run` and `isolyn serve`, and every
//! interface must agree with the same expectation.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use isolyn::engine::{
    CandidateStatus, CompletedExecution, Engine, EngineError, Policy, Report, Runtime, Variant,
    Worker,
};
use isolyn::{Access, Executor, Limits, MAX_INPUT_BYTES, Outcome, Requirement};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const EXIT_WAT: &str = r#"(module
  (import "wasi_snapshot_preview1" "proc_exit" (func $exit (param i32)))
  (memory (export "memory") 1)
  (func (export "_start") (call $exit (i32.const 7))))"#;

const FIXTURES: [(&str, &str); 3] = [
    ("echo", include_str!("fixtures/echo.wat")),
    ("spin", include_str!("fixtures/write-then-spin.wat")),
    ("exit", EXIT_WAT),
];

const CEILINGS: Limits = Limits {
    timeout: Duration::from_secs(3),
    memory_bytes: 64 * 1024 * 1024,
    output_bytes: 64 * 1024,
};

struct Settings {
    in_flight: usize,
    queued: usize,
    connections: usize,
    header_ms: u64,
    body_ms: u64,
    listen: &'static str,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            in_flight: 2,
            queued: 2,
            connections: 16,
            header_ms: 2_000,
            body_ms: 2_000,
            listen: "127.0.0.1:0",
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes the fixtures and a configuration into a fresh directory.
fn fixture(settings: &Settings) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let mut config = format!(
        r#"
[policy]
priority = ["wasmtime", "gvisor"]
requirements = {{ network = "denied" }}

[admission]
max_in_flight = {}
max_queued = {}

[limits]
timeout_ms = 3000
memory_bytes = 67108864
output_bytes = 65536

[defaults]
timeout_ms = 1000
memory_bytes = 67108864
output_bytes = 65536

[wasmtime]
workers = 2

[service]
listen = "{}"
max_connections = {}
header_timeout_ms = {}
body_timeout_ms = {}
"#,
        settings.in_flight,
        settings.queued,
        settings.listen,
        settings.connections,
        settings.header_ms,
        settings.body_ms,
    );
    for (name, source) in FIXTURES {
        let wasm = wat::parse_str(source).unwrap();
        std::fs::write(dir.path().join(format!("{name}.wasm")), &wasm).unwrap();
        config.push_str(&format!(
            "\n[[artifacts]]\nname = \"{name}-wasm\"\nruntime = \"wasmtime\"\npath = \"{name}.wasm\"\nsha256 = \"{}\"\n\n[[workloads]]\nname = \"{name}\"\nvariants = [\"{name}-wasm\"]\n",
            hex(&Sha256::digest(&wasm))
        ));
    }
    let path = dir.path().join("isolyn.toml");
    std::fs::write(&path, config).unwrap();
    (dir, path)
}

/// The same engine built directly through the library.
fn library_engine() -> Engine {
    let mut workers = Vec::new();
    for _ in 0..2 {
        let mut executor = Executor::new().unwrap();
        for (name, source) in FIXTURES {
            let wasm = wat::parse_str(source).unwrap();
            executor
                .register(&format!("{name}-wasm"), &wasm, Sha256::digest(&wasm).into())
                .unwrap();
        }
        workers.push(Worker::Wasmtime(executor));
    }
    let policy = Policy::new(
        &[Runtime::Wasmtime, Runtime::Gvisor],
        &[Requirement::Network(Access::Denied)],
        CEILINGS,
        false,
    )
    .unwrap();
    let mut engine = Engine::new(policy, workers, NonZeroUsize::new(2).unwrap(), 2);
    for (name, source) in FIXTURES {
        let wasm = wat::parse_str(source).unwrap();
        engine
            .register_workload(
                name,
                &[Variant {
                    runtime: Runtime::Wasmtime,
                    artifact: &format!("{name}-wasm"),
                    digest: Sha256::digest(&wasm).into(),
                }],
            )
            .unwrap();
    }
    engine
}

/// The native workflow runs a root-owned staged copy of the binary.
fn isolyn() -> Command {
    Command::new(std::env::var_os("ISOLYN_BIN").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_isolyn")),
        PathBuf::from,
    ))
}

struct Server {
    child: Child,
    addr: SocketAddr,
    log: Arc<Mutex<String>>,
    reader: Option<thread::JoinHandle<()>>,
}

impl Server {
    fn start(config: &Path) -> Self {
        let mut child = isolyn()
            .args(["serve", "--config"])
            .arg(config)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let log = Arc::new(Mutex::new(String::new()));
        let (sender, receiver) = mpsc::channel();
        let stderr = child.stderr.take().unwrap();
        let shared = log.clone();
        let reader = thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let line = line.unwrap();
                if let Some(addr) = line.strip_prefix("isolyn: listening on http://") {
                    let _ = sender.send(addr.parse::<SocketAddr>().unwrap());
                }
                let mut log = shared.lock().unwrap();
                log.push_str(&line);
                log.push('\n');
            }
        });
        let addr = receiver
            .recv_timeout(Duration::from_secs(20))
            .expect("server did not start");
        Self {
            child,
            addr,
            log,
            reader: Some(reader),
        }
    }

    fn log(&self) -> String {
        self.log.lock().unwrap().clone()
    }

    fn host(&self) -> String {
        self.addr.to_string()
    }

    /// Sends SIGTERM and waits for a clean exit.
    fn stop(mut self) -> (ExitStatus, String) {
        let pid = libc::pid_t::try_from(self.child.id()).unwrap();
        assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
        let status = self.child.wait().unwrap();
        self.reader.take().unwrap().join().unwrap();
        (status, self.log())
    }

    fn post(&self, path: &str, body: &str) -> (u16, Value) {
        let request = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.host(),
            body.len()
        );
        let (status, _, body) = exchange(self.addr, request.as_bytes());
        (status, serde_json::from_slice(&body).unwrap())
    }

    fn get(&self, path: &str) -> (u16, Value) {
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.host()
        );
        let (status, _, body) = exchange(self.addr, request.as_bytes());
        (status, serde_json::from_slice(&body).unwrap())
    }

    fn wait_for_in_flight(&self, count: u64) {
        let until = Instant::now() + Duration::from_secs(5);
        while self.get("/v1/health").1["in_flight"] != count {
            assert!(Instant::now() < until, "in_flight never reached {count}");
            thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Sends raw bytes and reads one response until the server closes.
fn exchange(addr: SocketAddr, request: &[u8]) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    stream.write_all(request).unwrap();
    read_response(&mut stream)
}

/// Reads one response with a Content-Length body. It stops once the body is
/// complete, so a reset after an early response cannot hide the response.
fn read_response(stream: &mut TcpStream) -> (u16, String, Vec<u8>) {
    let mut raw = Vec::new();
    let mut buffer = [0; 16 * 1024];
    loop {
        if let Some(split) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8(raw[..split].to_vec()).unwrap();
            let length: usize = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse().unwrap())
                })
                .expect("responses carry Content-Length");
            if raw.len() >= split + 4 + length {
                let status = head[9..12].parse().unwrap();
                return (status, head, raw[split + 4..split + 4 + length].to_vec());
            }
        }
        match stream.read(&mut buffer) {
            Ok(0) => panic!("incomplete response {:?}", String::from_utf8_lossy(&raw)),
            Ok(read) => raw.extend_from_slice(&buffer[..read]),
            Err(error) => panic!("{error} after {:?}", String::from_utf8_lossy(&raw)),
        }
    }
}

fn schema() -> &'static Value {
    static SCHEMA: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    SCHEMA.get_or_init(|| {
        serde_json::from_str(include_str!("../docs/api/isolyn-v1.schema.json")).unwrap()
    })
}

/// Validates a document against a definition in the published schema. Only
/// the keywords the schema uses are implemented.
fn validate(definition: &str, value: &Value) {
    fn check(rule: &Value, value: &Value, at: &str, errors: &mut Vec<String>) {
        if let Some(reference) = rule["$ref"].as_str() {
            let name = reference.strip_prefix("#/$defs/").unwrap();
            let target = &schema()["$defs"][name];
            assert!(target.is_object(), "unknown definition {name}");
            check(target, value, at, errors);
        }
        if let Some(options) = rule["enum"].as_array()
            && !options.contains(value)
        {
            errors.push(format!("{at}: {value} is not one of {options:?}"));
        }
        if let Some(kind) = rule["type"].as_str() {
            let matches = match kind {
                "object" => value.is_object(),
                "array" => value.is_array(),
                "string" => value.is_string(),
                "integer" => value.is_i64() || value.is_u64(),
                "boolean" => value.is_boolean(),
                other => panic!("unsupported type {other}"),
            };
            if !matches {
                errors.push(format!("{at}: {value} is not {kind}"));
                return;
            }
        }
        if let (Some(minimum), Some(number)) = (rule["minimum"].as_i64(), value.as_i64())
            && number < minimum
        {
            errors.push(format!("{at}: {number} < {minimum}"));
        }
        if let Some(text) = value.as_str() {
            let length = text.chars().count() as u64;
            if rule["minLength"].as_u64().is_some_and(|min| length < min)
                || rule["maxLength"].as_u64().is_some_and(|max| length > max)
            {
                errors.push(format!("{at}: length {length} out of bounds"));
            }
        }
        if let Some(items) = value.as_array() {
            if rule["minItems"]
                .as_u64()
                .is_some_and(|min| (items.len() as u64) < min)
                || rule["maxItems"]
                    .as_u64()
                    .is_some_and(|max| items.len() as u64 > max)
            {
                errors.push(format!("{at}: {} items out of bounds", items.len()));
            }
            if rule.get("items").is_some() {
                for (i, item) in items.iter().enumerate() {
                    check(&rule["items"], item, &format!("{at}[{i}]"), errors);
                }
            }
        }
        if let Some(object) = value.as_object() {
            for required in rule["required"].as_array().into_iter().flatten() {
                if !object.contains_key(required.as_str().unwrap()) {
                    errors.push(format!("{at}: missing {required}"));
                }
            }
            for (key, field) in object {
                match rule["properties"].get(key) {
                    Some(property) => check(property, field, &format!("{at}.{key}"), errors),
                    None if rule["additionalProperties"] == false => {
                        errors.push(format!("{at}: unexpected field {key}"))
                    }
                    None => {}
                }
            }
        }
    }
    let rule = &schema()["$defs"][definition];
    assert!(rule.is_object(), "unknown definition {definition}");
    let mut errors = Vec::new();
    check(rule, value, definition, &mut errors);
    assert!(errors.is_empty(), "{errors:#?}\n{value}");
}

#[test]
fn schema_validation_rejects_contract_violations() {
    let decision = json!({"selected": null, "candidates": [
        {"runtime": "wasmtime", "status": "unavailable"},
        {"runtime": "gvisor", "status": "unavailable"}]});
    validate(
        "Rejection",
        &json!({"error": {"code": "queue_full", "message": "full"}}),
    );
    for (definition, document) in [
        (
            "Rejection",
            json!({"error": {"code": "queue_full", "message": "full"}, "extra": 1}),
        ),
        (
            "Rejection",
            json!({"error": {"code": "queue_overflow", "message": "full"}}),
        ),
        ("Rejection", json!({"error": {"code": "queue_full"}})),
        (
            "SelectionResult",
            json!({"decision": {"selected": "docker", "candidates": []}}),
        ),
        (
            "ExecutionRequest",
            json!({"workload": "echo", "limits": {"timeout_ms": -1}}),
        ),
        ("ExecutionRequest", json!({"workload": ""})),
        (
            "ExecutionResult",
            json!({"execution_id": "1", "workload": "echo", "decision": decision,
                                   "outcome": "succeeded", "admission_us": "5"}),
        ),
    ] {
        let result = std::panic::catch_unwind(|| validate(definition, &document));
        assert!(result.is_err(), "{definition} accepted {document}");
    }
}

/// Validates a CLI or HTTP execution response by its status.
fn validate_response(status: u16, body: &Value) {
    validate(
        if status == 200 {
            "ExecutionResult"
        } else {
            "Rejection"
        },
        body,
    );
}

fn without_timing(mut value: Value) -> Value {
    for field in ["execution_id", "admission_us", "elapsed_us"] {
        value.as_object_mut().unwrap().remove(field);
    }
    value
}

fn run_cli(config: &Path, request: &str) -> (i32, Value) {
    let mut child = isolyn()
        .args(["run", "--config"])
        .arg(config)
        .args(["--request", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let request = request.to_owned();
    let writer = thread::spawn(move || stdin.write_all(request.as_bytes()));
    let output = child.wait_with_output().unwrap();
    writer.join().unwrap().unwrap();
    (
        output.status.code().unwrap(),
        serde_json::from_slice(&output.stdout).unwrap(),
    )
}

enum Expected {
    Ran {
        outcome: Outcome,
        exit_code: Option<i32>,
        stdout: Vec<u8>,
        truncated: bool,
    },
    Rejected {
        code: &'static str,
        status: u16,
        matches: fn(&EngineError) -> bool,
        candidates: Option<[&'static str; 2]>,
    },
}

fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Succeeded => "succeeded",
        Outcome::GuestFailed => "guest_failed",
        Outcome::TimedOut => "timed_out",
        _ => unreachable!(),
    }
}

fn check_library(engine: &Engine, request: &Value, expected: &Expected) {
    let input = BASE64
        .decode(request["input_base64"].as_str().unwrap_or(""))
        .unwrap();
    let limits = Limits {
        timeout: Duration::from_millis(request["limits"]["timeout_ms"].as_u64().unwrap_or(1000)),
        output_bytes: request["limits"]["output_bytes"]
            .as_u64()
            .map_or(CEILINGS.output_bytes, |v| v as usize),
        ..CEILINGS
    };
    let preference = match request["runtime"].as_str() {
        Some("wasmtime") => isolyn::engine::Preference::Explicit(Runtime::Wasmtime),
        Some("gvisor") => isolyn::engine::Preference::Explicit(Runtime::Gvisor),
        _ => isolyn::engine::Preference::Auto,
    };
    let requirements: Vec<Requirement> = match request["requirements"]["memory"].as_str() {
        Some("host_resident_memory") => vec![Requirement::Memory(
            isolyn::MemoryAccounting::HostResidentMemory,
        )],
        _ => match request["requirements"]["network"].as_str() {
            Some("allowed") => vec![Requirement::Network(Access::Allowed)],
            _ => vec![],
        },
    };
    let result = engine.execute(isolyn::engine::Request {
        workload: request["workload"].as_str().unwrap(),
        preference,
        input,
        limits,
        requirements: &requirements,
        cancellation: None,
    });
    match (expected, result) {
        (
            Expected::Ran {
                outcome,
                exit_code,
                stdout,
                truncated,
            },
            Ok(Report {
                execution: Ok(CompletedExecution::Wasmtime(execution)),
                ..
            }),
        ) => {
            assert_eq!(execution.outcome, *outcome);
            assert_eq!(execution.exit_code, *exit_code);
            assert_eq!(&execution.stdout.bytes, stdout);
            assert_eq!(execution.stdout.truncated, *truncated);
        }
        (Expected::Rejected { matches, .. }, Err(error)) => {
            assert!(matches(&error), "{error:?}")
        }
        (_, other) => panic!("library result {other:?}"),
    }
}

fn check_json(body: &Value, status: u16, expected: &Expected) {
    validate_response(status, body);
    match expected {
        Expected::Ran {
            outcome,
            exit_code,
            stdout,
            truncated,
        } => {
            assert_eq!(status, 200, "{body}");
            assert_eq!(body["outcome"], outcome_name(*outcome), "{body}");
            assert_eq!(body["exit_code"].as_i64(), exit_code.map(i64::from));
            assert_eq!(
                BASE64
                    .decode(body["stdout_base64"].as_str().unwrap())
                    .unwrap(),
                *stdout
            );
            assert_eq!(body["stdout_truncated"], *truncated);
            assert_eq!(body["decision"]["selected"], "wasmtime");
            assert_eq!(body["artifact_sha256"].as_str().unwrap().len(), 64);
        }
        Expected::Rejected {
            code,
            status: expected_status,
            candidates,
            ..
        } => {
            assert_eq!(status, *expected_status, "{body}");
            assert_eq!(body["error"]["code"], *code, "{body}");
            match candidates {
                Some([wasmtime, gvisor]) => {
                    assert_eq!(body["decision"]["selected"], Value::Null);
                    assert_eq!(body["decision"]["candidates"][0]["status"], *wasmtime);
                    assert_eq!(body["decision"]["candidates"][1]["status"], *gvisor);
                }
                None => assert!(body.get("decision").is_none(), "{body}"),
            }
        }
    }
}

#[test]
fn library_cli_and_http_agree_on_results_and_errors() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let engine = library_engine();
    let large = BASE64.encode(vec![b'x'; MAX_INPUT_BYTES + 1]);
    let cases: Vec<(Value, Expected)> = vec![
        (
            json!({"workload": "echo", "input_base64": BASE64.encode(b"hello")}),
            Expected::Ran {
                outcome: Outcome::Succeeded,
                exit_code: Some(0),
                stdout: b"hello".to_vec(),
                truncated: false,
            },
        ),
        (
            json!({"workload": "echo", "runtime": "wasmtime", "input_base64": BASE64.encode([0, 255, 10]),
                   "requirements": {"isolation": "in_process_wasm", "network": "denied"}}),
            Expected::Ran {
                outcome: Outcome::Succeeded,
                exit_code: Some(0),
                stdout: vec![0, 255, 10],
                truncated: false,
            },
        ),
        (
            json!({"workload": "echo", "input_base64": BASE64.encode([b'a'; 100]),
                   "limits": {"output_bytes": 10}}),
            Expected::Ran {
                outcome: Outcome::Succeeded,
                exit_code: Some(0),
                stdout: vec![b'a'; 10],
                truncated: true,
            },
        ),
        (
            json!({"workload": "exit"}),
            Expected::Ran {
                outcome: Outcome::GuestFailed,
                exit_code: Some(7),
                stdout: vec![],
                truncated: false,
            },
        ),
        (
            json!({"workload": "spin", "limits": {"timeout_ms": 100}}),
            Expected::Ran {
                outcome: Outcome::TimedOut,
                exit_code: None,
                stdout: b"ready".to_vec(),
                truncated: false,
            },
        ),
        (
            json!({"workload": "missing"}),
            Expected::Rejected {
                code: "unknown_workload",
                status: 404,
                matches: |e| matches!(e, EngineError::UnknownWorkload),
                candidates: None,
            },
        ),
        (
            json!({"workload": "echo", "runtime": "gvisor"}),
            Expected::Rejected {
                code: "no_eligible_runtime",
                status: 422,
                matches: |e| matches!(e, EngineError::NoEligibleRuntime(d) if d.candidates[1].status == CandidateStatus::Unavailable),
                candidates: Some(["excluded_by_preference", "unavailable"]),
            },
        ),
        (
            json!({"workload": "echo", "requirements": {"memory": "host_resident_memory"}}),
            Expected::Rejected {
                code: "no_eligible_runtime",
                status: 422,
                matches: |e| matches!(e, EngineError::NoEligibleRuntime(d) if matches!(d.candidates[0].status, CandidateStatus::Unsupported(_))),
                candidates: Some(["unsupported", "unavailable"]),
            },
        ),
        (
            json!({"workload": "echo", "limits": {"timeout_ms": 3001}}),
            Expected::Rejected {
                code: "no_eligible_runtime",
                status: 422,
                matches: |e| matches!(e, EngineError::NoEligibleRuntime(d) if d.candidates[0].status == CandidateStatus::InvalidLimits),
                candidates: Some(["invalid_limits", "unavailable"]),
            },
        ),
        (
            json!({"workload": "echo", "limits": {"timeout_ms": 0}}),
            Expected::Rejected {
                code: "no_eligible_runtime",
                status: 422,
                matches: |e| matches!(e, EngineError::NoEligibleRuntime(_)),
                candidates: Some(["invalid_limits", "unavailable"]),
            },
        ),
        (
            json!({"workload": "echo", "input_base64": large}),
            Expected::Rejected {
                code: "no_eligible_runtime",
                status: 422,
                matches: |e| matches!(e, EngineError::NoEligibleRuntime(d) if d.candidates[0].status == CandidateStatus::InputTooLarge),
                candidates: Some(["input_too_large", "unavailable"]),
            },
        ),
        (
            json!({"workload": "echo", "requirements": {"network": "allowed"}}),
            Expected::Rejected {
                code: "conflicting_requirements",
                status: 400,
                matches: |e| matches!(e, EngineError::ConflictingRequirements(..)),
                candidates: None,
            },
        ),
    ];
    for (request, expected) in &cases {
        validate("ExecutionRequest", request);
        check_library(&engine, request, expected);
        let text = request.to_string();
        let (status, http) = server.post("/v1/executions", &text);
        check_json(&http, status, expected);
        let (exit, cli) = run_cli(&config, &text);
        check_json(&cli, status, expected);
        let expected_exit = match (status, http["outcome"].as_str()) {
            (200, Some("succeeded")) => 0,
            (200, _) => 1,
            _ => 3,
        };
        assert_eq!(exit, expected_exit, "{cli}");
        assert_eq!(without_timing(http), without_timing(cli), "{text}");
    }

    // Requests the engine never sees are rejected identically by both.
    for body in [
        r#"{"workload":"echo","input_base64":"aGk"}"#,
        r#"{"workload":"echo","unknown":true}"#,
        r#"{"workload":"echo","requirements":{"gpu":"any"}}"#,
        r#"{"workload":"echo","runtime":"docker"}"#,
        "not json",
    ] {
        let (status, http) = server.post("/v1/executions", body);
        let (exit, cli) = run_cli(&config, body);
        assert_eq!((status, exit), (400, 3));
        assert_eq!(http["error"]["code"], "invalid_request");
        validate("Rejection", &http);
        assert_eq!(without_timing(http), without_timing(cli));
    }

    // A limit rejection names the runtime, the limit and its maximum.
    let body = r#"{"workload":"echo","limits":{"timeout_ms":3001,"output_bytes":70000}}"#;
    let (status, http) = server.post("/v1/executions", body);
    assert_eq!(status, 422);
    assert_eq!(
        http["error"]["message"],
        "no runtime satisfies the request: wasmtime: timeout_ms 3001 exceeds 3000; \
         wasmtime: output_bytes 70000 exceeds 65536"
    );
    let (_, cli) = run_cli(&config, body);
    assert_eq!(without_timing(cli), without_timing(http));

    // Selection explains the same decision without running the guest.
    let (status, selection) = server.post(
        "/v1/selections",
        r#"{"workload":"echo","runtime":"gvisor"}"#,
    );
    assert_eq!(status, 200);
    validate("SelectionResult", &selection);
    let (status, health) = server.get("/v1/health");
    assert_eq!(status, 200);
    validate("Health", &health);
    let (status, workloads) = server.get("/v1/workloads");
    assert_eq!(status, 200);
    validate("Workloads", &workloads);
    assert_eq!(
        workloads["workloads"].as_array().unwrap().len(),
        FIXTURES.len()
    );
    assert_eq!(
        selection,
        json!({"decision": {"selected": null, "candidates": [
            {"runtime": "wasmtime", "status": "excluded_by_preference"},
            {"runtime": "gvisor", "status": "unavailable"}]}})
    );

    // The flag form builds the same request as a request document.
    let output = isolyn()
        .args(["run", "--config"])
        .arg(&config)
        .args([
            "--workload",
            "echo",
            "--runtime",
            "wasmtime",
            "--require",
            "network=denied",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            child.stdin.take().unwrap().write_all(b"flags")?;
            child.wait_with_output()
        })
        .unwrap();
    assert!(output.status.success());
    let flags: Value = serde_json::from_slice(&output.stdout).unwrap();
    let (_, http) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "runtime": "wasmtime", "requirements": {"network": "denied"},
                "input_base64": BASE64.encode(b"flags")})
        .to_string(),
    );
    assert_eq!(without_timing(flags), without_timing(http));

    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_rejects_non_local_and_non_json_requests() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let host = server.host();
    let port = server.addr.port();
    let echo = r#"{"workload":"echo"}"#;
    let post = |headers: &str| {
        format!(
            "POST /v1/executions HTTP/1.1\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{echo}",
            echo.len()
        )
    };
    let json = "Content-Type: application/json\r\n";
    let cases = [
        (
            post(&format!("Host: localhost:{port}\r\n{json}")),
            200,
            None,
        ),
        (
            post(&format!(
                "Host: LOCALHOST:{port}\r\n{json}Sec-Fetch-Site: none\r\n"
            )),
            200,
            None,
        ),
        (
            post(&format!("Host: evil.example:{port}\r\n{json}")),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: 127.0.0.1:{}\r\n{json}", port + 1)),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: {host}\r\nHost: {host}\r\n{json}")),
            421,
            Some("invalid_host"),
        ),
        (post(json), 421, Some("invalid_host")),
        (
            format!(
                "POST http://{host}/v1/executions HTTP/1.1\r\nHost: {host}\r\n{json}Content-Length: {}\r\nConnection: close\r\n\r\n{echo}",
                echo.len()
            ),
            421,
            Some("invalid_host"),
        ),
        (
            post(&format!("Host: {host}\r\n{json}Origin: http://{host}\r\n")),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!("Host: {host}\r\n{json}Origin: null\r\n")),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!(
                "Host: {host}\r\n{json}Sec-Fetch-Site: cross-site\r\n"
            )),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!(
                "Host: {host}\r\n{json}Sec-Fetch-Site: same-origin\r\n"
            )),
            403,
            Some("origin_forbidden"),
        ),
        (
            post(&format!("Host: {host}\r\nContent-Type: text/plain\r\n")),
            415,
            Some("unsupported_media_type"),
        ),
        (
            post(&format!(
                "Host: {host}\r\nContent-Type: application/x-www-form-urlencoded\r\n"
            )),
            415,
            Some("unsupported_media_type"),
        ),
        (
            post(&format!("Host: {host}\r\n")),
            415,
            Some("unsupported_media_type"),
        ),
        (
            format!("GET /v1/executions HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            405,
            Some("method_not_allowed"),
        ),
        (
            format!("DELETE /v1/health HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            405,
            Some("method_not_allowed"),
        ),
        (
            format!("GET /v2/health HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
            404,
            Some("not_found"),
        ),
        (
            "GET /v1/health HTTP/1.0\r\n\r\n".to_owned(),
            421,
            Some("invalid_host"),
        ),
    ];
    for (request, status, code) in cases {
        let (actual, head, body) = exchange(server.addr, request.as_bytes());
        assert_eq!(actual, status, "{request}\n{head}");
        let head = head.to_ascii_lowercase();
        assert!(head.contains("content-type: application/json"), "{head}");
        assert!(head.contains("cache-control: no-store"), "{head}");
        assert!(!head.contains("access-control-"), "{head}");
        let body: Value = serde_json::from_slice(&body).unwrap();
        validate_response(actual, &body);
        if let Some(code) = code {
            assert_eq!(body["error"]["code"], code, "{request}");
        }
        if status == 405 {
            assert!(head.contains("allow: "), "{head}");
        }
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_bounds_request_bodies_and_slow_clients() {
    let (_dir, config) = fixture(&Settings {
        header_ms: 300,
        body_ms: 300,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let host = server.host();
    let max_body = (MAX_INPUT_BYTES.div_ceil(3) * 4 + 16 * 1024) as u64;

    // A declared length over the bound is refused before the body is read.
    let (status, head, body) = exchange(
        server.addr,
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            max_body + 1
        )
        .as_bytes(),
    );
    assert_eq!(status, 413, "{head}");
    assert!(head.to_ascii_lowercase().contains("connection: close"));
    let body: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(body["error"]["code"], "payload_too_large");

    // A chunked body is counted as it arrives. The upload runs on its own
    // thread so the early response is read while the client is still sending.
    let mut stream = TcpStream::connect(server.addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mut upload = stream.try_clone().unwrap();
    let head = format!(
        "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\n\r\n"
    );
    let writer = thread::spawn(move || {
        upload.write_all(head.as_bytes())?;
        let chunk = vec![b' '; 64 * 1024];
        let mut sent = 0;
        while sent <= max_body {
            write!(upload, "{:x}\r\n", chunk.len())?;
            upload.write_all(&chunk)?;
            upload.write_all(b"\r\n")?;
            sent += chunk.len() as u64;
        }
        Ok::<_, std::io::Error>(())
    });
    let (status, _, body) = read_response(&mut stream);
    let _ = writer.join().unwrap();
    assert_eq!(status, 413);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "payload_too_large"
    );

    // An accepted body that stops arriving times out.
    let started = Instant::now();
    let (status, _, body) = exchange(
        server.addr,
        format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {host}\r\nContent-Type: application/json\r\nContent-Length: 50\r\n\r\n{{\"work"
        )
        .as_bytes(),
    );
    assert_eq!(status, 408);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "request_timeout"
    );
    assert!(started.elapsed() >= Duration::from_millis(300));

    // Incomplete headers and idle keep-alive connections are closed.
    for prefix in [&b""[..], b"GET /v1/health HTTP/1.1\r\nHost: "] {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        stream.write_all(prefix).unwrap();
        let started = Instant::now();
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
        let waited = started.elapsed();
        assert!(
            waited >= Duration::from_millis(250) && waited < Duration::from_secs(4),
            "{waited:?}"
        );
        assert!(!String::from_utf8_lossy(&rest).contains(" 200 "));
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn http_caps_open_connections() {
    let (_dir, config) = fixture(&Settings {
        connections: 2,
        header_ms: 5_000,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let held: Vec<TcpStream> = (0..2)
        .map(|_| TcpStream::connect(server.addr).unwrap())
        .collect();
    // Give the accept loop time to take both permits.
    thread::sleep(Duration::from_millis(100));
    let mut refused = TcpStream::connect(server.addr).unwrap();
    refused
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let (status, _, body) = read_response(&mut refused);
    assert_eq!(status, 503);
    assert_eq!(
        serde_json::from_slice::<Value>(&body).unwrap()["error"]["code"],
        "too_many_connections"
    );
    drop(held);
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "GET /v1/health HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            server.host()
        )
        .unwrap();
        if read_response(&mut stream).0 == 200 {
            break;
        }
        assert!(
            Instant::now() < until,
            "released connections were not reused"
        );
        thread::sleep(Duration::from_millis(20));
    }
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

fn spin_request(timeout_ms: u64) -> String {
    json!({"workload": "spin", "limits": {"timeout_ms": timeout_ms}}).to_string()
}

#[test]
fn http_admission_is_bounded_and_queue_time_counts_against_the_deadline() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 1,
        ..Settings::default()
    });
    let server = Arc::new(Server::start(&config));
    let running = {
        let server = server.clone();
        thread::spawn(move || server.post("/v1/executions", &spin_request(1_500)))
    };
    server.wait_for_in_flight(1);

    let queued = {
        let server = server.clone();
        thread::spawn(move || {
            let started = Instant::now();
            let result = server.post("/v1/executions", &spin_request(300));
            (started.elapsed(), result)
        })
    };
    let until = Instant::now() + Duration::from_secs(5);
    while server.get("/v1/health").1["queued"] != 1 {
        assert!(Instant::now() < until, "request never queued");
        thread::sleep(Duration::from_millis(5));
    }
    // The engine holds one running and one queued request; nothing else waits.
    let (status, full) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
    assert_eq!(status, 503);
    assert_eq!(full["error"]["code"], "queue_full");

    let (waited, (status, expired)) = queued.join().unwrap();
    assert_eq!(status, 503, "{expired}");
    assert_eq!(expired["error"]["code"], "admission_timed_out");
    assert!(
        waited >= Duration::from_millis(290) && waited < Duration::from_millis(1_400),
        "{waited:?}"
    );

    let (status, ran) = running.join().unwrap();
    assert_eq!(status, 200);
    assert_eq!(ran["outcome"], "timed_out");
    let (_, health) = server.get("/v1/health");
    assert_eq!(health["in_flight"], 0);
    assert_eq!(health["queued"], 0);
    assert_eq!(health["status"], "ok");

    let server = Arc::try_unwrap(server).ok().unwrap();
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
}

#[test]
fn client_disconnect_cancels_execution_and_returns_capacity_after_cleanup() {
    let (_dir, config) = fixture(&Settings {
        in_flight: 1,
        queued: 0,
        ..Settings::default()
    });
    let server = Server::start(&config);
    let body = spin_request(3_000);
    let mut stream = TcpStream::connect(server.addr).unwrap();
    write!(
        stream,
        "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        server.host(),
        body.len()
    )
    .unwrap();
    server.wait_for_in_flight(1);
    let (status, full) = server.post("/v1/executions", r#"{"workload":"echo"}"#);
    assert_eq!(
        (status, full["error"]["code"].as_str()),
        (503, Some("queue_full"))
    );

    let disconnected = Instant::now();
    stream.shutdown(Shutdown::Both).unwrap();
    drop(stream);
    server.wait_for_in_flight(0);
    let released = disconnected.elapsed();
    assert!(released < Duration::from_secs(1), "{released:?}");

    let (status, echo) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(b"next")}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(echo["outcome"], "succeeded");
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    let cancelled: Vec<&str> = log
        .lines()
        .filter(|line| line.contains("workload=spin"))
        .collect();
    assert_eq!(cancelled.len(), 1, "{log}");
    assert!(
        cancelled[0].contains("status=200 workload=spin runtime=wasmtime outcome=cancelled"),
        "{log}"
    );
    eprintln!("disconnect released capacity in {released:?}");
}

#[test]
fn shutdown_cancels_in_flight_work_and_logs_no_guest_data() {
    let (_dir, config) = fixture(&Settings::default());
    let server = Server::start(&config);
    let marker = "guest-secret-7d1f";
    let (status, echo) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(marker)}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(
        BASE64
            .decode(echo["stdout_base64"].as_str().unwrap())
            .unwrap(),
        marker.as_bytes()
    );

    // A body at the output ceiling stays within the documented response bound.
    let (status, large) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": BASE64.encode(vec![b'z'; 70_000])}).to_string(),
    );
    assert_eq!(status, 200);
    assert_eq!(large["stdout_truncated"], true);
    let encoded = large.to_string().len();
    assert!(
        encoded <= (64 * 1024usize).div_ceil(3) * 4 + 4 + 8 * 1024,
        "{encoded}"
    );

    let (addr, host) = (server.addr, server.host());
    let spinning = thread::spawn(move || {
        let body = spin_request(3_000);
        let mut stream = TcpStream::connect(addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        write!(
                stream,
                "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                host,
                body.len()
            )
            .unwrap();
        let mut rest = Vec::new();
        let _ = stream.read_to_end(&mut rest);
    });
    server.wait_for_in_flight(1);
    let started = Instant::now();
    let (status, log) = server.stop();
    spinning.join().unwrap();
    assert!(status.success(), "{log}");
    assert!(started.elapsed() < Duration::from_secs(2), "{log}");
    assert!(log.contains("outcome=cancelled"), "{log}");
    assert!(log.contains("drained=true quarantined=0"), "{log}");
    assert!(!log.contains(marker), "{log}");
    assert!(!log.contains(&BASE64.encode(marker)), "{log}");
}

fn check_config(config: &Path) -> (i32, String) {
    let output = isolyn()
        .args(["check", "--config"])
        .arg(config)
        .output()
        .unwrap();
    (
        output.status.code().unwrap(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn startup_rejects_unsafe_or_oversized_configuration() {
    let (dir, config) = fixture(&Settings::default());
    let (code, _) = check_config(&config);
    assert_eq!(code, 0);
    let original = std::fs::read_to_string(&config).unwrap();
    let replace = |from: &str, to: &str| {
        assert!(original.contains(from), "{from}");
        std::fs::write(&config, original.replacen(from, to, 1)).unwrap();
        check_config(&config)
    };

    for (from, to, message) in [
        ("127.0.0.1:0", "0.0.0.0:0", "not a loopback address"),
        ("127.0.0.1:0", "[::]:0", "not a loopback address"),
        ("workers = 2", "workers = 65", "wasmtime.workers"),
        (
            "max_in_flight = 2",
            "max_in_flight = 0",
            "admission.max_in_flight",
        ),
        (
            "max_queued = 2",
            "max_queued = 4097",
            "admission.max_queued",
        ),
        (
            "max_connections = 16",
            "max_connections = 257",
            "service.max_connections",
        ),
        (
            "[admission]",
            "unexpected = 1\n[admission]",
            "unknown field",
        ),
        (
            "timeout_ms = 1000",
            "timeout_ms = 3001",
            "defaults must not exceed limits",
        ),
        // A ceiling no configured runtime can honour would make part of the
        // advertised range unusable.
        (
            "timeout_ms = 3000",
            "timeout_ms = 5000",
            "limits.timeout_ms 5000 exceeds the largest runtime maximum 3000",
        ),
        (
            "memory_bytes = 67108864\noutput_bytes = 65536\n\n[defaults]",
            "memory_bytes = 134217728\noutput_bytes = 65536\n\n[defaults]",
            "limits.memory_bytes 134217728 exceeds the largest runtime maximum 67108864",
        ),
        (
            "network = \"denied\"",
            "network = \"closed\"",
            "policy.requirements",
        ),
        (
            "[[workloads]]\nname = \"exit\"\nvariants = [\"exit-wasm\"]\n",
            "",
            "not used by any workload",
        ),
        (
            "variants = [\"echo-wasm\"]",
            "variants = [\"echo-native\"]",
            "unknown artifact",
        ),
        (
            "runtime = \"wasmtime\"",
            "runtime = \"gvisor\"",
            "needs a [gvisor] section",
        ),
    ] {
        let (code, stderr) = replace(from, to);
        assert_eq!(code, 2, "{to}: {stderr}");
        assert!(stderr.contains(message), "{to}: {stderr}");
    }

    // A changed artifact is caught by its pinned digest.
    std::fs::write(&config, &original).unwrap();
    std::fs::write(
        dir.path().join("echo.wasm"),
        wat::parse_str("(module)").unwrap(),
    )
    .unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(
        stderr.contains("echo-wasm: sha256 digest mismatch"),
        "{stderr}"
    );

    // Startup work is bounded before any artifact is read: 64 workers each
    // holding a 5 MiB artifact exceeds the prepared-byte budget.
    let sparse = std::fs::File::create(dir.path().join("spin.wasm")).unwrap();
    sparse.set_len(5 * 1024 * 1024).unwrap();
    std::fs::write(&config, original.replacen("workers = 2", "workers = 64", 1)).unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(stderr.contains("workers times artifact bytes"), "{stderr}");

    // The configuration file itself is size-bounded.
    let mut padded = original.clone();
    padded.push_str(&format!("# {}\n", "x".repeat(1024 * 1024)));
    std::fs::write(&config, padded).unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(stderr.contains("larger than"), "{stderr}");

    // An explicit listen override is also restricted to loopback.
    std::fs::write(
        dir.path().join("spin.wasm"),
        wat::parse_str(FIXTURES[1].1).unwrap(),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("echo.wasm"),
        wat::parse_str(FIXTURES[0].1).unwrap(),
    )
    .unwrap();
    std::fs::write(&config, &original).unwrap();
    let output = isolyn()
        .args(["serve", "--config"])
        .arg(&config)
        .args(["--listen", "0.0.0.0:0"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("not a loopback address"));
}

#[cfg(target_os = "linux")]
fn native_leftovers() -> Vec<std::ffi::OsString> {
    ["ISOLYN_GVISOR_SCRATCH", "ISOLYN_GVISOR_CGROUP"]
        .iter()
        .flat_map(|name| std::fs::read_dir(std::env::var_os(name).unwrap()).unwrap())
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name.to_string_lossy().starts_with("isolyn-"))
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_http_matches_cli_and_cancels_on_disconnect() {
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let setting = |name: &str| {
        let value = std::env::var(name).unwrap_or_else(|_| panic!("{name} is required"));
        format!("{value:?}")
    };
    let dir = tempfile::tempdir().unwrap();
    let wasm = wat::parse_str(FIXTURES[0].1).unwrap();
    std::fs::write(dir.path().join("echo.wasm"), &wasm).unwrap();
    let fixture = std::env::var("ISOLYN_NATIVE_FIXTURE").unwrap();
    let elf = std::fs::read(&fixture).unwrap();
    let config = dir.path().join("isolyn.toml");
    std::fs::write(
        &config,
        format!(
            r#"[policy]
priority = ["gvisor", "wasmtime"]
allow_sandbox_loopback = true

[admission]
max_in_flight = 1
max_queued = 0

[limits]
timeout_ms = 10000
memory_bytes = 67108864
output_bytes = 65536

[defaults]
timeout_ms = 3000
memory_bytes = 67108864
output_bytes = 65536

[wasmtime]
workers = 1

[gvisor]
workers = 1
runsc_dir = {}
scratch = {}
cgroup_parent = {}

[service]
listen = "127.0.0.1:0"

[[artifacts]]
name = "echo-wasm"
runtime = "wasmtime"
path = "echo.wasm"
sha256 = "{}"

[[artifacts]]
name = "echo-native"
runtime = "gvisor"
path = {fixture:?}
sha256 = "{}"

[[workloads]]
name = "echo"
variants = ["echo-native", "echo-wasm"]
"#,
            setting("ISOLYN_RUNSC_DIR"),
            setting("ISOLYN_GVISOR_SCRATCH"),
            setting("ISOLYN_GVISOR_CGROUP"),
            hex(&Sha256::digest(&wasm)),
            hex(&Sha256::digest(&elf)),
        ),
    )
    .unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 0, "{stderr}");
    // Defaults must be usable by every configured runtime.
    let valid = std::fs::read_to_string(&config).unwrap();
    std::fs::write(
        &config,
        valid.replacen(
            "[defaults]\ntimeout_ms = 3000\nmemory_bytes = 67108864",
            "[defaults]\ntimeout_ms = 3000\nmemory_bytes = 16777216",
            1,
        ),
    )
    .unwrap();
    let (code, stderr) = check_config(&config);
    assert_eq!(code, 2);
    assert!(
        stderr.contains(
            "defaults are not accepted by gvisor: memory_bytes 16777216 is below 67108864"
        ),
        "{stderr}"
    );
    std::fs::write(&config, valid).unwrap();

    let server = Server::start(&config);
    let echo =
        json!({"workload": "echo", "input_base64": BASE64.encode(b"native\0http")}).to_string();
    let (status, native) = server.post("/v1/executions", &echo);
    assert_eq!(status, 200, "{native}");
    assert_eq!(native["decision"]["selected"], "gvisor");
    assert_eq!(
        native["decision"]["candidates"][0]["status"],
        "lower_priority"
    );
    assert_eq!(native["outcome"], "succeeded");
    assert_eq!(native["exit_code"], 0);
    assert_eq!(native["artifact_sha256"], hex(&Sha256::digest(&elf)));
    assert_eq!(
        BASE64
            .decode(native["stdout_base64"].as_str().unwrap())
            .unwrap(),
        b"native\0http"
    );
    let (status, wasm_run) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "runtime": "wasmtime", "input_base64": BASE64.encode(b"native\0http")})
            .to_string(),
    );
    assert_eq!(status, 200, "{wasm_run}");
    assert_eq!(wasm_run["decision"]["selected"], "wasmtime");
    assert_eq!(wasm_run["stdout_base64"], native["stdout_base64"]);
    let (status, rejected) = server.post(
        "/v1/executions",
        r#"{"workload":"echo","runtime":"wasmtime","requirements":{"isolation":"gvisor_sandbox"}}"#,
    );
    assert_eq!(status, 422, "{rejected}");
    assert_eq!(
        rejected["decision"]["candidates"][0]["status"],
        "unsupported"
    );
    assert_eq!(
        rejected["decision"]["candidates"][1]["status"],
        "excluded_by_preference"
    );

    // A disconnected client cancels the running native guest.
    let body =
        json!({"workload": "echo", "runtime": "gvisor", "input_base64": BASE64.encode([6, b'H']),
                      "limits": {"timeout_ms": 10000}})
        .to_string();
    let mut stream = TcpStream::connect(server.addr).unwrap();
    write!(
        stream,
        "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        server.host(),
        body.len()
    )
    .unwrap();
    server.wait_for_in_flight(1);
    let parent = PathBuf::from(std::env::var_os("ISOLYN_GVISOR_CGROUP").unwrap());
    let until = Instant::now() + Duration::from_secs(10);
    let group = loop {
        let populated = std::fs::read_dir(&parent).unwrap().find_map(|entry| {
            let path = entry.unwrap().path();
            let events = std::fs::read_to_string(path.join("cgroup.events")).ok()?;
            (path.file_name()?.to_string_lossy().starts_with("isolyn-")
                && events.contains("populated 1"))
            .then_some(path)
        });
        if let Some(group) = populated {
            break group;
        }
        assert!(Instant::now() < until, "native guest never started");
        thread::sleep(Duration::from_millis(10));
    };
    let disconnected = Instant::now();
    stream.shutdown(Shutdown::Both).unwrap();
    drop(stream);
    let until = Instant::now() + Duration::from_secs(10);
    while server.get("/v1/health").1["in_flight"] != 0 {
        assert!(Instant::now() < until, "capacity was not released");
        thread::sleep(Duration::from_millis(10));
    }
    let released = disconnected.elapsed();
    assert!(!group.exists(), "{group:?}");
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
    let (_, health) = server.get("/v1/health");
    assert_eq!(health["status"], "ok", "{health}");
    assert_eq!(health["quarantined"], 0);

    let (status, again) = server.post("/v1/executions", &echo);
    assert_eq!(
        (status, again["outcome"].as_str()),
        (200, Some("succeeded")),
        "{again}"
    );
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    assert!(
        log.contains("workload=echo runtime=gvisor outcome=cancelled"),
        "{log}"
    );
    eprintln!("native disconnect released capacity in {released:?}");

    let (exit, cli) = run_cli(&config, &echo);
    assert_eq!(exit, 0, "{cli}");
    assert_eq!(without_timing(cli), without_timing(native));
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
}

#[test]
fn published_examples_match_the_fixture_and_configuration_rules() {
    let wasm = wat::parse_str(FIXTURES[0].1).unwrap();
    assert_eq!(std::fs::read("docs/api/examples/echo.wasm").unwrap(), wasm);
    let (code, stderr) = check_config(Path::new("docs/api/examples/isolyn.toml"));
    assert_eq!(code, 0, "{stderr}");
}
