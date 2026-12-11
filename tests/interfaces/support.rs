//! Fixtures, process and HTTP helpers shared by the interface tests.

pub(crate) use std::io::{BufRead, BufReader, Read, Write};
pub(crate) use std::net::{Shutdown, SocketAddr, TcpStream};
pub(crate) use std::num::NonZeroUsize;
pub(crate) use std::path::{Path, PathBuf};
pub(crate) use std::process::{Child, Command, ExitStatus, Stdio};
pub(crate) use std::sync::mpsc;
pub(crate) use std::sync::{Arc, Mutex};
pub(crate) use std::thread;
pub(crate) use std::time::{Duration, Instant};

pub(crate) use base64::Engine as _;
pub(crate) use base64::engine::general_purpose::STANDARD as BASE64;
pub(crate) use isolyn::engine::{
    CandidateStatus, CompletedExecution, Engine, EngineError, Policy, Report, Runtime, Variant,
    Worker,
};
pub(crate) use isolyn::wasmtime::WasmtimeExecutor;
pub(crate) use isolyn::{Access, Limits, MAX_INPUT_BYTES, Outcome, Requirement};
pub(crate) use serde_json::{Value, json};
pub(crate) use sha2::{Digest, Sha256};

pub(crate) const EXIT_WAT: &str = r#"(module
  (import "wasi_snapshot_preview1" "proc_exit" (func $exit (param i32)))
  (memory (export "memory") 1)
  (func (export "_start") (call $exit (i32.const 7))))"#;

pub(crate) const FIXTURES: [(&str, &str); 3] = [
    ("echo", include_str!("../fixtures/echo.wat")),
    ("spin", include_str!("../fixtures/write-then-spin.wat")),
    ("exit", EXIT_WAT),
];

pub(crate) const CEILINGS: Limits = Limits {
    timeout: Duration::from_secs(3),
    memory_bytes: 64 * 1024 * 1024,
    output_bytes: 64 * 1024,
};

pub(crate) struct Settings {
    pub(crate) in_flight: usize,
    pub(crate) queued: usize,
    pub(crate) connections: usize,
    pub(crate) header_ms: u64,
    pub(crate) body_ms: u64,
    pub(crate) listen: &'static str,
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

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Writes the fixtures and a configuration into a fresh directory.
pub(crate) fn fixture(settings: &Settings) -> (tempfile::TempDir, PathBuf) {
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
pub(crate) fn library_engine() -> Engine {
    let mut workers = Vec::new();
    for _ in 0..2 {
        let mut executor = WasmtimeExecutor::new().unwrap();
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
pub(crate) fn isolyn() -> Command {
    Command::new(std::env::var_os("ISOLYN_BIN").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_isolyn")),
        PathBuf::from,
    ))
}

pub(crate) struct Server {
    child: Child,
    pub(crate) addr: SocketAddr,
    log: Arc<Mutex<String>>,
    reader: Option<thread::JoinHandle<()>>,
}

impl Server {
    pub(crate) fn start(config: &Path) -> Self {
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

    pub(crate) fn log(&self) -> String {
        self.log.lock().unwrap().clone()
    }

    pub(crate) fn host(&self) -> String {
        self.addr.to_string()
    }

    /// Sends SIGTERM and waits for a clean exit.
    pub(crate) fn stop(mut self) -> (ExitStatus, String) {
        let pid = libc::pid_t::try_from(self.child.id()).unwrap();
        assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
        let status = self.child.wait().unwrap();
        self.reader.take().unwrap().join().unwrap();
        (status, self.log())
    }

    pub(crate) fn post(&self, path: &str, body: &str) -> (u16, Value) {
        let request = format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            self.host(),
            body.len()
        );
        let (status, _, body) = exchange(self.addr, request.as_bytes());
        (status, serde_json::from_slice(&body).unwrap())
    }

    pub(crate) fn get(&self, path: &str) -> (u16, Value) {
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            self.host()
        );
        let (status, _, body) = exchange(self.addr, request.as_bytes());
        (status, serde_json::from_slice(&body).unwrap())
    }

    pub(crate) fn wait_for_in_flight(&self, count: u64) {
        let until = Instant::now() + Duration::from_secs(5);
        while self.get("/v1/health").1["in_flight"] != count {
            assert!(Instant::now() < until, "in_flight never reached {count}");
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Waits until `runtime` has `count` idle workers. A request counts as in
    /// flight once admitted, but holds a worker only after its runtime is
    /// selected and a worker leased.
    pub(crate) fn wait_for_idle(&self, runtime: &str, count: u64) {
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            let health = self.get("/v1/health").1;
            let idle = health["runtimes"]
                .as_array()
                .and_then(|all| all.iter().find(|r| r["runtime"] == runtime))
                .map(|r| r["idle"].clone());
            if idle == Some(count.into()) {
                return;
            }
            assert!(
                Instant::now() < until,
                "{runtime} never had {count} idle: {health}"
            );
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
pub(crate) fn exchange(addr: SocketAddr, request: &[u8]) -> (u16, String, Vec<u8>) {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(20)))
        .unwrap();
    stream.write_all(request).unwrap();
    read_response(&mut stream)
}

/// Reads one response with a Content-Length body. It stops once the body is
/// complete, so a reset after an early response cannot hide the response.
pub(crate) fn read_response(stream: &mut TcpStream) -> (u16, String, Vec<u8>) {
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

pub(crate) fn without_timing(mut value: Value) -> Value {
    for field in ["execution_id", "admission_us", "elapsed_us"] {
        value.as_object_mut().unwrap().remove(field);
    }
    value
}

pub(crate) fn run_cli(config: &Path, request: &str) -> (i32, Value) {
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

pub(crate) fn spin_request(timeout_ms: u64) -> String {
    json!({"workload": "spin", "limits": {"timeout_ms": timeout_ms}}).to_string()
}

pub(crate) fn check_config(config: &Path) -> (i32, String) {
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
