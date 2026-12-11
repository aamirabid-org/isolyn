//! The native gVisor interface check, run only on the dedicated worker.

use crate::schema::*;
use crate::support::*;

fn native_leftovers() -> Vec<std::ffi::OsString> {
    ["ISOLYN_GVISOR_SCRATCH", "ISOLYN_GVISOR_CGROUP"]
        .iter()
        .flat_map(|name| std::fs::read_dir(std::env::var_os(name).unwrap()).unwrap())
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| name.to_string_lossy().starts_with("isolyn-"))
        .collect()
}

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
