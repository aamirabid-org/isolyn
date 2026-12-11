//! Service overhead: the same echo request through the in-process managed
//! engine, through HTTP on one persistent connection, and through HTTP with a
//! fresh connection per request. Paths rotate per trial. The HTTP server is
//! the release `isolyn` binary on loopback.
//!
//! Output is CSV on standard output: `mode,path,trial,elapsed_ns,executions`.
//! Latency rows hold one execution; batch rows hold `CLIENTS * RUNS_PER_CLIENT`.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::num::NonZeroUsize;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use isolyn::engine::{
    CompletedExecution, Engine, Policy, Preference, Request, Runtime, Variant, Worker,
};
use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{CancellationToken, Limits, Outcome};
use sha2::{Digest, Sha256};

const INPUT: [u8; 256] = [b'x'; 256];
const WORKERS: usize = 4;
const WARMUP: usize = 30;
const SAMPLES: usize = 300;
const CLIENTS: usize = 4;
const RUNS_PER_CLIENT: usize = 100;
const BATCHES: usize = 9;

#[derive(Clone, Copy)]
enum Path {
    Library,
    Persistent,
    Fresh,
}

const PATHS: [Path; 3] = [Path::Library, Path::Persistent, Path::Fresh];

impl Path {
    fn name(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Persistent => "http_persistent",
            Self::Fresh => "http_fresh",
        }
    }
}

struct Server(Child, SocketAddr);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn start_server(dir: &std::path::Path, wasm: &[u8]) -> Server {
    std::fs::write(dir.join("echo.wasm"), wasm).unwrap();
    let config = dir.join("isolyn.toml");
    std::fs::write(
        &config,
        format!(
            r#"[policy]
priority = ["wasmtime"]

[admission]
max_in_flight = {WORKERS}
max_queued = 64

[limits]
timeout_ms = 3000
memory_bytes = 67108864
output_bytes = 65536

[wasmtime]
workers = {WORKERS}

[service]
listen = "127.0.0.1:0"
max_connections = 64

[[artifacts]]
name = "echo"
runtime = "wasmtime"
path = "echo.wasm"
sha256 = "{}"

[[workloads]]
name = "echo"
variants = ["echo"]
"#,
            hex(&Sha256::digest(wasm))
        ),
    )
    .unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_isolyn"))
        .args(["serve", "--config"])
        .arg(&config)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stderr.take().unwrap()).lines();
    let addr = lines
        .by_ref()
        .find_map(|line| {
            line.unwrap()
                .strip_prefix("isolyn: listening on http://")
                .map(|a| a.parse().unwrap())
        })
        .expect("server did not start");
    // Keep draining per-request log lines so the server never blocks on stderr.
    thread::spawn(move || lines.for_each(drop));
    Server(child, addr)
}

fn library_engine(wasm: &[u8]) -> Engine {
    let digest = Sha256::digest(wasm).into();
    let workers = (0..WORKERS)
        .map(|_| {
            let mut executor = WasmtimeExecutor::new().unwrap();
            executor.register("echo", wasm, digest).unwrap();
            Worker::Wasmtime(executor)
        })
        .collect();
    let policy = Policy::new(&[Runtime::Wasmtime], &[], Limits::default(), false).unwrap();
    let mut engine = Engine::new(policy, workers, NonZeroUsize::new(WORKERS).unwrap(), 64);
    engine
        .register_workload(
            "echo",
            &[Variant {
                runtime: Runtime::Wasmtime,
                artifact: "echo",
                digest,
            }],
        )
        .unwrap();
    engine
}

struct Client {
    addr: SocketAddr,
    request: Vec<u8>,
    persistent: Option<TcpStream>,
    buffer: Vec<u8>,
}

impl Client {
    fn new(addr: SocketAddr) -> Self {
        let body = format!(
            r#"{{"workload":"echo","input_base64":"{}"}}"#,
            BASE64.encode(INPUT)
        );
        let request = format!(
            "POST /v1/executions HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        Self {
            addr,
            request: request.into_bytes(),
            persistent: None,
            buffer: Vec::with_capacity(4096),
        }
    }

    fn connect(&self) -> TcpStream {
        let stream = TcpStream::connect(self.addr).unwrap();
        stream.set_nodelay(true).unwrap();
        stream
    }

    /// Sends one request and reads its complete response. The fresh path
    /// connects, sends, reads and closes inside the measured call.
    fn execute(&mut self, fresh: bool) -> &[u8] {
        let mut fresh_stream;
        let stream = if fresh {
            fresh_stream = self.connect();
            &mut fresh_stream
        } else {
            if self.persistent.is_none() {
                self.persistent = Some(self.connect());
            }
            self.persistent.as_mut().unwrap()
        };
        stream.write_all(&self.request).unwrap();
        self.buffer.clear();
        let mut chunk = [0; 4096];
        loop {
            let read = stream.read(&mut chunk).unwrap();
            assert_ne!(read, 0, "connection closed early");
            self.buffer.extend_from_slice(&chunk[..read]);
            let Some(split) = self.buffer.windows(4).position(|w| w == b"\r\n\r\n") else {
                continue;
            };
            let head = std::str::from_utf8(&self.buffer[..split]).unwrap();
            let length: usize = head
                .lines()
                .find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse().unwrap())
                })
                .unwrap();
            if self.buffer.len() >= split + 4 + length {
                assert!(head.starts_with("HTTP/1.1 200 "), "{head}");
                return &self.buffer[split + 4..split + 4 + length];
            }
        }
    }
}

fn check_http(body: &[u8]) {
    let value: serde_json::Value = serde_json::from_slice(body).unwrap();
    assert_eq!(value["outcome"], "succeeded");
    assert_eq!(
        BASE64
            .decode(value["stdout_base64"].as_str().unwrap())
            .unwrap(),
        INPUT
    );
}

fn run_library(engine: &Engine, token: &CancellationToken) -> Duration {
    let start = Instant::now();
    let report = engine
        .execute(Request {
            workload: "echo",
            preference: Preference::Auto,
            input: INPUT.to_vec(),
            limits: Limits::default(),
            requirements: &[],
            cancellation: Some(token),
        })
        .unwrap();
    let elapsed = start.elapsed();
    let Ok(CompletedExecution::Wasmtime(execution)) = report.execution else {
        panic!("echo failed");
    };
    assert_eq!(execution.outcome, Outcome::Succeeded);
    assert_eq!(execution.stdout.bytes, INPUT);
    elapsed
}

fn measure(
    path: Path,
    engine: &Engine,
    client: &mut Client,
    token: &CancellationToken,
) -> Duration {
    match path {
        Path::Library => run_library(engine, token),
        Path::Persistent | Path::Fresh => {
            let start = Instant::now();
            let body = client.execute(matches!(path, Path::Fresh)).to_vec();
            let elapsed = start.elapsed();
            check_http(&body);
            elapsed
        }
    }
}

fn batch(path: Path, engine: &Arc<Engine>, addr: SocketAddr) -> Duration {
    let barrier = Arc::new(Barrier::new(CLIENTS + 1));
    let handles: Vec<_> = (0..CLIENTS)
        .map(|_| {
            let barrier = barrier.clone();
            let engine = engine.clone();
            thread::spawn(move || {
                let mut client = Client::new(addr);
                let token = CancellationToken::default();
                if matches!(path, Path::Persistent) {
                    client.persistent = Some(client.connect());
                }
                barrier.wait();
                for _ in 0..RUNS_PER_CLIENT {
                    measure(path, &engine, &mut client, &token);
                }
            })
        })
        .collect();
    barrier.wait();
    let start = Instant::now();
    for handle in handles {
        handle.join().unwrap();
    }
    start.elapsed()
}

fn main() -> io::Result<()> {
    // `cargo bench` passes `--bench`; there are no other options.
    let wasm = wat::parse_str(include_str!("../tests/fixtures/echo.wat")).unwrap();
    let dir = tempfile::tempdir()?;
    let server = start_server(dir.path(), &wasm);
    let engine = Arc::new(library_engine(&wasm));
    let token = CancellationToken::default();
    let mut client = Client::new(server.1);

    let mut out = io::stdout().lock();
    writeln!(out, "mode,path,trial,elapsed_ns,executions")?;
    for trial in 0..(WARMUP + SAMPLES) {
        for offset in 0..PATHS.len() {
            let path = PATHS[(trial + offset) % PATHS.len()];
            let elapsed = measure(path, &engine, &mut client, &token);
            if trial >= WARMUP {
                writeln!(
                    out,
                    "latency,{},{},{},1",
                    path.name(),
                    trial - WARMUP + 1,
                    elapsed.as_nanos()
                )?;
            }
        }
    }
    for index in 0..BATCHES {
        for offset in 0..PATHS.len() {
            let path = PATHS[(index + offset) % PATHS.len()];
            let elapsed = batch(path, &engine, server.1);
            writeln!(
                out,
                "batch,{},{},{},{}",
                path.name(),
                index + 1,
                elapsed.as_nanos(),
                CLIENTS * RUNS_PER_CLIENT
            )?;
        }
    }
    Ok(())
}
