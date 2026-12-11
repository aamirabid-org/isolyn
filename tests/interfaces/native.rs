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
        if Instant::now() >= until {
            // Record whether the guest was still running, then let the
            // execution end so the service log shows its final outcome.
            let events = std::fs::read_to_string(group.join("cgroup.events")).ok();
            let late = Instant::now() + Duration::from_secs(15);
            while server.get("/v1/health").1["in_flight"] != 0 && Instant::now() < late {
                thread::sleep(Duration::from_millis(50));
            }
            panic!(
                "capacity was not released 10 s after the disconnect; guest group {group:?} \
                 events then {events:?}; in_flight 0 after {:?}\nservice log:\n{}",
                disconnected.elapsed(),
                server.log()
            );
        }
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

/// Request, outcome, exit code, stdout and whether stdout was truncated.
type RanCase<'a> = (Value, &'a str, Option<i64>, &'a [u8], bool);
/// Request, HTTP status, error code, candidate statuses and a message fragment.
type RejectedCase<'a> = (Value, u16, &'a str, Option<[&'a str; 2]>, &'a str);

/// The shared conformance cases on the native runtime: each request gives the
/// same result through HTTP and `isolyn run`, valid against the schema.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_cli_and_http_agree_on_the_shared_cases() {
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let setting = |name: &str| {
        let value = std::env::var(name).unwrap_or_else(|_| panic!("{name} is required"));
        format!("{value:?}")
    };
    let fixture = std::env::var("ISOLYN_NATIVE_FIXTURE").unwrap();
    let elf = std::fs::read(&fixture).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("isolyn.toml");
    std::fs::write(
        &config,
        format!(
            r#"[policy]
priority = ["gvisor"]
allow_sandbox_loopback = true

[admission]
max_in_flight = 1
max_queued = 0

[limits]
timeout_ms = 10000
memory_bytes = 67108864
output_bytes = 65536

[gvisor]
workers = 1
runsc_dir = {}
scratch = {}
cgroup_parent = {}

[service]
listen = "127.0.0.1:0"

[[artifacts]]
name = "echo-native"
runtime = "gvisor"
path = {fixture:?}
sha256 = "{}"

[[workloads]]
name = "echo"
variants = ["echo-native"]
"#,
            setting("ISOLYN_RUNSC_DIR"),
            setting("ISOLYN_GVISOR_SCRATCH"),
            setting("ISOLYN_GVISOR_CGROUP"),
            hex(&Sha256::digest(&elf)),
        ),
    )
    .unwrap();
    let server = Server::start(&config);
    let input = |bytes: &[u8]| BASE64.encode(bytes);
    let ran: Vec<RanCase> = vec![
        (
            json!({"workload": "echo", "input_base64": input(b"hello")}),
            "succeeded",
            Some(0),
            b"hello",
            false,
        ),
        (
            json!({"workload": "echo", "input_base64": input(&[b'z', 0, 255, 10])}),
            "succeeded",
            Some(0),
            &[b'z', 0, 255, 10],
            false,
        ),
        (
            json!({"workload": "echo", "input_base64": input(&[b'a'; 100]), "limits": {"output_bytes": 10}}),
            "succeeded",
            Some(0),
            &[b'a'; 10],
            true,
        ),
        (
            json!({"workload": "echo", "input_base64": input(&[4, 7])}),
            "guest_failed",
            Some(7),
            b"out",
            false,
        ),
        (
            json!({"workload": "echo", "input_base64": input(&[0]), "limits": {"timeout_ms": 500}}),
            "timed_out",
            None,
            b"ready",
            false,
        ),
        (
            json!({"workload": "echo", "input_base64": input(&[3])}),
            "resource_exhausted",
            None,
            b"",
            false,
        ),
    ];
    for (request, outcome, exit_code, stdout, truncated) in &ran {
        let text = request.to_string();
        let (status, http) = server.post("/v1/executions", &text);
        validate_response(status, &http);
        assert_eq!(
            (status, http["outcome"].as_str()),
            (200, Some(*outcome)),
            "{http}"
        );
        assert_eq!(http["decision"]["selected"], "gvisor");
        assert_eq!(http["exit_code"].as_i64(), *exit_code, "{http}");
        assert_eq!(
            BASE64
                .decode(http["stdout_base64"].as_str().unwrap())
                .unwrap(),
            *stdout,
            "{http}"
        );
        assert_eq!(http["stdout_truncated"], *truncated, "{http}");
        if *outcome == "resource_exhausted" {
            assert_eq!(http["exhausted_limit"], "memory_bytes", "{http}");
        }
        let (exit, cli) = run_cli(&config, &text);
        assert_eq!(exit, if *outcome == "succeeded" { 0 } else { 1 }, "{cli}");
        assert_eq!(without_timing(cli), without_timing(http));
    }

    let (status, illegal) = server.post(
        "/v1/executions",
        &json!({"workload": "echo", "input_base64": input(&[5])}).to_string(),
    );
    validate_response(status, &illegal);
    assert_eq!(
        (status, illegal["outcome"].as_str()),
        (200, Some("guest_failed")),
        "{illegal}"
    );

    let rejected: Vec<RejectedCase> = vec![
        (
            json!({"workload": "missing"}),
            404,
            "unknown_workload",
            None,
            "",
        ),
        (
            json!({"workload": "echo", "runtime": "wasmtime"}),
            422,
            "no_eligible_runtime",
            Some(["disabled_by_policy", "excluded_by_preference"]),
            "",
        ),
        (
            json!({"workload": "echo", "requirements": {"isolation": "in_process_wasm"}}),
            422,
            "no_eligible_runtime",
            Some(["disabled_by_policy", "unsupported"]),
            "",
        ),
        (
            json!({"workload": "echo", "limits": {"timeout_ms": 10001}}),
            422,
            "no_eligible_runtime",
            Some(["disabled_by_policy", "invalid_limits"]),
            "gvisor: timeout_ms 10001 exceeds 10000",
        ),
        (
            json!({"workload": "echo", "limits": {"memory_bytes": 16777216}}),
            422,
            "no_eligible_runtime",
            Some(["disabled_by_policy", "invalid_limits"]),
            "gvisor: memory_bytes 16777216 is below 67108864",
        ),
    ];
    for (request, expected_status, code, candidates, message) in &rejected {
        let text = request.to_string();
        let (status, http) = server.post("/v1/executions", &text);
        validate_response(status, &http);
        assert_eq!(
            (status, http["error"]["code"].as_str()),
            (*expected_status, Some(*code)),
            "{http}"
        );
        if let Some([wasmtime, gvisor]) = candidates {
            assert_eq!(
                http["decision"]["candidates"][0]["status"], *wasmtime,
                "{http}"
            );
            assert_eq!(
                http["decision"]["candidates"][1]["status"], *gvisor,
                "{http}"
            );
        }
        assert!(
            http["error"]["message"].as_str().unwrap().contains(message),
            "{http}"
        );
        let (exit, cli) = run_cli(&config, &text);
        assert_eq!(exit, 3, "{cli}");
        assert_eq!(without_timing(cli), without_timing(http));
    }

    let (_, health) = server.get("/v1/health");
    assert_eq!(
        (health["in_flight"].as_u64(), health["quarantined"].as_u64()),
        (Some(0), Some(0)),
        "{health}"
    );
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
}

/// Native service overhead: the same echo through the in-process engine, HTTP
/// on one persistent connection and HTTP with a fresh connection per request.
/// Every call starts a fresh sandbox. Paths rotate per trial.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_service_overhead_benchmark() {
    use std::io::BufWriter;

    use isolyn::gvisor::GvisorExecutor;

    const WARMUP: usize = 5;
    const TRIALS: usize = 120;
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let path = |name: &str| PathBuf::from(std::env::var_os(name).expect(name));
    let elf = std::fs::read(path("ISOLYN_NATIVE_FIXTURE")).unwrap();
    let digest: [u8; 32] = Sha256::digest(&elf).into();
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join("isolyn.toml");
    std::fs::write(
        &config,
        format!(
            "[policy]\npriority = [\"gvisor\"]\nallow_sandbox_loopback = true\n\n[admission]\nmax_in_flight = 1\nmax_queued = 0\n\n\
             [limits]\ntimeout_ms = 10000\nmemory_bytes = 134217728\noutput_bytes = 65536\n\n\
             [gvisor]\nworkers = 1\nrunsc_dir = {:?}\nscratch = {:?}\ncgroup_parent = {:?}\n\n\
             [service]\nlisten = \"127.0.0.1:0\"\n\n\
             [[artifacts]]\nname = \"echo\"\nruntime = \"gvisor\"\npath = {:?}\nsha256 = \"{}\"\n\n\
             [[workloads]]\nname = \"echo\"\nvariants = [\"echo\"]\n",
            path("ISOLYN_RUNSC_DIR"),
            path("ISOLYN_GVISOR_SCRATCH"),
            path("ISOLYN_GVISOR_CGROUP"),
            path("ISOLYN_NATIVE_FIXTURE"),
            hex(&digest)
        ),
    )
    .unwrap();
    let server = Server::start(&config);

    let mut executor = GvisorExecutor::open(
        &path("ISOLYN_RUNSC_DIR"),
        &path("ISOLYN_GVISOR_SCRATCH"),
        &path("ISOLYN_GVISOR_CGROUP"),
    )
    .unwrap();
    executor.register("echo", &elf, digest).unwrap();
    let limits = Limits {
        timeout: Duration::from_secs(10),
        memory_bytes: 128 * 1024 * 1024,
        output_bytes: 65536,
    };
    let policy = Policy::new(&[Runtime::Gvisor], &[], limits, true).unwrap();
    let mut engine = Engine::new(policy, vec![Worker::Gvisor(executor)], NonZeroUsize::MIN, 0);
    engine
        .register_workload(
            "echo",
            &[Variant {
                runtime: Runtime::Gvisor,
                artifact: "echo",
                digest,
            }],
        )
        .unwrap();

    let payload = [b'x'; 256];
    let body = json!({"workload": "echo", "input_base64": BASE64.encode(payload),
                      "limits": {"memory_bytes": 134217728}})
    .to_string();
    let request = format!(
        "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        server.host(),
        body.len()
    );
    let check_http = |status: u16, response: &[u8]| {
        assert_eq!(status, 200);
        let value: Value = serde_json::from_slice(response).unwrap();
        assert_eq!(value["outcome"], "succeeded", "{value}");
        assert_eq!(
            BASE64
                .decode(value["stdout_base64"].as_str().unwrap())
                .unwrap(),
            payload
        );
    };
    let mut persistent = TcpStream::connect(server.addr).unwrap();
    persistent.set_nodelay(true).unwrap();
    let mut samples = BufWriter::new(std::fs::File::create(path("ISOLYN_NATIVE_SERVICE")).unwrap());
    writeln!(samples, "path,trial,elapsed_ns").unwrap();
    for trial in 0..WARMUP + TRIALS {
        for offset in 0..3 {
            let which = (trial + offset) % 3;
            let started = Instant::now();
            match which {
                0 => {
                    let report = engine
                        .execute(isolyn::engine::Request {
                            workload: "echo",
                            preference: isolyn::engine::Preference::Auto,
                            input: payload.to_vec(),
                            limits,
                            requirements: &[],
                            cancellation: None,
                        })
                        .unwrap();
                    let execution = report.execution.unwrap();
                    assert_eq!(execution.outcome(), Outcome::Succeeded);
                    assert_eq!(execution.stdout().bytes, payload);
                }
                1 => {
                    persistent.write_all(request.as_bytes()).unwrap();
                    let (status, _, response) = read_response(&mut persistent);
                    check_http(status, &response);
                }
                _ => {
                    let mut fresh = TcpStream::connect(server.addr).unwrap();
                    fresh.set_nodelay(true).unwrap();
                    fresh.write_all(request.as_bytes()).unwrap();
                    let (status, _, response) = read_response(&mut fresh);
                    check_http(status, &response);
                }
            }
            let elapsed = started.elapsed().as_nanos();
            if trial >= WARMUP {
                let name = ["library", "http_persistent", "http_fresh"][which];
                writeln!(samples, "{name},{},{elapsed}", trial - WARMUP + 1).unwrap();
            }
        }
    }
    samples.flush().unwrap();
    drop(persistent);
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
}

/// A gVisor-only service with two workers, two global slots and no queue.
fn native_only_config(dir: &Path) -> PathBuf {
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let setting = |name: &str| {
        let value = std::env::var(name).unwrap_or_else(|_| panic!("{name} is required"));
        format!("{value:?}")
    };
    let fixture = std::env::var("ISOLYN_NATIVE_FIXTURE").unwrap();
    let elf = std::fs::read(&fixture).unwrap();
    let config = dir.join("isolyn.toml");
    std::fs::write(
        &config,
        format!(
            r#"[policy]
priority = ["gvisor"]
allow_sandbox_loopback = true

[admission]
max_in_flight = 2
max_queued = 0

[limits]
timeout_ms = 10000
memory_bytes = 67108864
output_bytes = 65536

[defaults]
timeout_ms = 10000
memory_bytes = 67108864
output_bytes = 65536

[gvisor]
workers = 2
runsc_dir = {}
scratch = {}
cgroup_parent = {}

[service]
listen = "127.0.0.1:0"

[[artifacts]]
name = "echo-native"
runtime = "gvisor"
path = {fixture:?}
sha256 = "{}"

[[workloads]]
name = "echo"
variants = ["echo-native"]
"#,
            setting("ISOLYN_RUNSC_DIR"),
            setting("ISOLYN_GVISOR_SCRATCH"),
            setting("ISOLYN_GVISOR_CGROUP"),
            hex(&Sha256::digest(&elf)),
        ),
    )
    .unwrap();
    config
}

/// Client disconnects at every point of native sandbox startup. Each request
/// asks for a 10 s spinning guest and is abandoned after 0 to 119 ms, which
/// spans request parsing, admission, `runsc create`, `start` and the running
/// guest. Capacity must return within 3 s every time, so a cancellation that
/// is lost and left to the deadline fails the test. The second phase cancels
/// while a peer execution runs on the other worker; the peer must succeed.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_disconnects_throughout_startup_release_capacity_and_spare_peers() {
    const RELEASE: Duration = Duration::from_secs(3);
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let dir = tempfile::tempdir().unwrap();
    let config = native_only_config(dir.path());
    let server = Server::start(&config);
    let spin = json!({"workload": "echo", "input_base64": BASE64.encode([6, b'H'])}).to_string();
    // Alternate a fragmented request (one write per format piece, as in the
    // original disconnect test) with a single write.
    let abandon = |delay: Duration, fragmented: bool| {
        let mut stream = TcpStream::connect(server.addr).unwrap();
        stream.set_nodelay(!fragmented).unwrap();
        if fragmented {
            write!(
                stream,
                "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{spin}",
                server.host(),
                spin.len()
            )
            .unwrap();
        } else {
            stream
                .write_all(
                    format!(
                        "POST /v1/executions HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{spin}",
                        server.host(),
                        spin.len()
                    )
                    .as_bytes(),
                )
                .unwrap();
        }
        thread::sleep(delay);
        let disconnected = Instant::now();
        stream.shutdown(Shutdown::Both).unwrap();
        drop(stream);
        disconnected
    };
    let released = |disconnected: Instant, label: &str| -> Duration {
        loop {
            let (_, health) = server.get("/v1/health");
            if health["in_flight"] == 0 {
                assert_eq!(health["quarantined"], 0, "{label}: {health}");
                return disconnected.elapsed();
            }
            if disconnected.elapsed() > RELEASE {
                let late = Instant::now() + Duration::from_secs(15);
                while server.get("/v1/health").1["in_flight"] != 0 && Instant::now() < late {
                    thread::sleep(Duration::from_millis(50));
                }
                panic!(
                    "{label}: capacity not released {RELEASE:?} after the disconnect; \
                     in_flight 0 after {:?}; leftovers {:?}\nservice log:\n{}",
                    disconnected.elapsed(),
                    native_leftovers(),
                    server.log()
                );
            }
            thread::sleep(Duration::from_millis(2));
        }
    };

    let mut sweep = Vec::new();
    for step in 0..120u64 {
        let label = format!("sweep {step} ms");
        let disconnected = abandon(Duration::from_millis(step), step % 2 == 0);
        sweep.push(released(disconnected, &label));
        assert!(
            native_leftovers().is_empty(),
            "{label}: {:?}",
            native_leftovers()
        );
    }

    let peer = json!({"workload": "echo", "input_base64": BASE64.encode(b"peer")}).to_string();
    let mut concurrent = Vec::new();
    for step in 0..40u64 {
        let label = format!("concurrent {} ms", step * 3);
        let (disconnected, (status, body)) = thread::scope(|scope| {
            let peer = scope.spawn(|| server.post("/v1/executions", &peer));
            let disconnected = abandon(Duration::from_millis(step * 3), step % 2 == 1);
            (disconnected, peer.join().unwrap())
        });
        assert_eq!(status, 200, "{label}: {body}");
        assert_eq!(body["outcome"], "succeeded", "{label}: {body}");
        assert_eq!(
            BASE64
                .decode(body["stdout_base64"].as_str().unwrap())
                .unwrap(),
            b"peer",
            "{label}"
        );
        concurrent.push(released(disconnected, &label));
        assert!(
            native_leftovers().is_empty(),
            "{label}: {:?}",
            native_leftovers()
        );
    }

    let (_, health) = server.get("/v1/health");
    assert_eq!(health["status"], "ok", "{health}");
    let (status, log) = server.stop();
    assert!(status.success(), "{log}");
    let count = |needle: &str| log.lines().filter(|line| line.contains(needle)).count();
    let disconnected = count("cancelled: client disconnected");
    let cancelled = count("outcome=cancelled");
    // A disconnect before the body is read never reaches the engine, and one
    // before admission is rejected as cancelled. Every other abandoned
    // execution must end cancelled, never by its 10 s deadline.
    assert_eq!(count("outcome=timed_out"), 0, "{log}");
    assert_eq!(disconnected, cancelled + count("code=cancelled"), "{log}");
    assert_eq!(count("outcome=succeeded"), 40, "{log}");
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
    let summary = |name: &str, samples: &mut Vec<Duration>| {
        samples.sort();
        eprintln!(
            "{name}: n={} min={:?} median={:?} max={:?}",
            samples.len(),
            samples[0],
            samples[samples.len() / 2],
            samples[samples.len() - 1]
        );
    };
    summary("startup sweep release", &mut sweep);
    summary("concurrent release", &mut concurrent);
    eprintln!("admitted and cancelled by disconnect: {cancelled} of 160");
}

/// A file in a native scratch bundle that even root cannot remove: the
/// immutable attribute makes removing the bundle fail after the runtime has
/// deleted the sandbox and its cgroup. Dropping it clears the attribute.
struct ImmutableFile(PathBuf);

impl ImmutableFile {
    fn create(path: PathBuf) -> Self {
        std::fs::write(&path, b"").unwrap();
        let pinned = Self(path);
        pinned.chattr("+i");
        assert_eq!(
            std::fs::remove_file(&pinned.0).unwrap_err().kind(),
            std::io::ErrorKind::PermissionDenied,
            "the immutable attribute did not prevent removal"
        );
        pinned
    }

    fn chattr(&self, flag: &str) {
        let status = Command::new("/usr/bin/chattr")
            .arg(flag)
            .arg(&self.0)
            .status()
            .unwrap();
        assert!(status.success(), "chattr {flag} {:?}: {status}", self.0);
    }
}

impl Drop for ImmutableFile {
    fn drop(&mut self) {
        let _ = Command::new("/usr/bin/chattr")
            .arg("-i")
            .arg(&self.0)
            .status();
    }
}

/// Scratch removal fails after a guest times out. The client receives
/// `cleanup_failed` with the original `timed_out` outcome; the worker is
/// retired and its slot stays charged; health reports the service degraded
/// with exact counts; the other worker keeps serving and is never handed the
/// retired worker's requests; admission counts the retained slot; removing the
/// leftovers by hand does not return the slot; and shutdown reports failure.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_scratch_removal_failure_retires_one_worker_and_health_reports_it() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::start(&native_only_config(dir.path()));
    let scratch = PathBuf::from(std::env::var_os("ISOLYN_GVISOR_SCRATCH").unwrap());
    let parent = PathBuf::from(std::env::var_os("ISOLYN_GVISOR_CGROUP").unwrap());
    let spin = |timeout_ms: u64| {
        json!({"workload": "echo", "input_base64": BASE64.encode([6, b'S']),
               "limits": {"timeout_ms": timeout_ms}})
        .to_string()
    };
    let echo = json!({"workload": "echo", "input_base64": BASE64.encode(b"peer")}).to_string();
    let running_group = || {
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let populated = std::fs::read_dir(&parent).unwrap().find_map(|entry| {
                let path = entry.unwrap().path();
                let events = std::fs::read_to_string(path.join("cgroup.events")).ok()?;
                (path.file_name()?.to_string_lossy().starts_with("isolyn-")
                    && events.contains("populated 1"))
                .then_some(path)
            });
            if let Some(group) = populated {
                return group;
            }
            assert!(Instant::now() < until, "native guest never started");
            thread::sleep(Duration::from_millis(10));
        }
    };
    let gvisor_health = |health: &Value| {
        (
            health["runtimes"][0]["healthy"].as_u64(),
            health["runtimes"][0]["idle"].as_u64(),
        )
    };

    let (status, health) = server.get("/v1/health");
    assert_eq!(status, 200);
    assert_eq!(health["status"], "ok", "{health}");
    assert_eq!(gvisor_health(&health), (Some(2), Some(2)), "{health}");

    let (failed, bundle, pin) = thread::scope(|scope| {
        let run = scope.spawn(|| server.post("/v1/executions", &spin(2000)));
        let group = running_group();
        let bundle = scratch.join(group.file_name().unwrap());
        let pin = ImmutableFile::create(bundle.join("verification-immutable"));
        let (status, body) = run.join().unwrap();
        assert_eq!(status, 200, "{body}");
        assert!(!group.exists(), "runtime cleanup left {group:?}");
        (body, bundle, pin)
    });
    assert_eq!(failed["error"]["code"], "cleanup_failed", "{failed}");
    assert_eq!(failed["original_outcome"], "timed_out", "{failed}");
    assert_eq!(failed["outcome"], "infrastructure_error", "{failed}");
    assert!(bundle.join("verification-immutable").exists());

    let (status, health) = server.get("/v1/health");
    assert_eq!(status, 200);
    assert_eq!(health["status"], "degraded", "{health}");
    assert_eq!(health["quarantined"], 1, "{health}");
    assert_eq!(health["in_flight"], 1, "{health}");
    assert_eq!(health["queued"], 0, "{health}");
    assert_eq!(health["runtimes"][0]["workers"], 2, "{health}");
    assert_eq!(gvisor_health(&health), (Some(1), Some(1)), "{health}");

    // Every later request runs on the remaining worker. A request handed to
    // the retired worker would return `worker_quarantined` instead.
    for _ in 0..3 {
        let (status, body) = server.post("/v1/executions", &echo);
        assert_eq!(
            (status, body["outcome"].as_str()),
            (200, Some("succeeded")),
            "{body}"
        );
        assert_eq!(
            BASE64
                .decode(body["stdout_base64"].as_str().unwrap())
                .unwrap(),
            b"peer"
        );
    }

    // With the remaining worker busy, the retained slot fills the global limit
    // of two and the request is rejected at once rather than queued.
    thread::scope(|scope| {
        let busy = scope.spawn(|| server.post("/v1/executions", &spin(2000)));
        server.wait_for_in_flight(2);
        let (status, body) = server.post("/v1/executions", &echo);
        assert_eq!(
            (status, body["error"]["code"].as_str()),
            (503, Some("queue_full")),
            "{body}"
        );
        let (status, body) = busy.join().unwrap();
        assert_eq!(
            (status, body["outcome"].as_str()),
            (200, Some("timed_out")),
            "{body}"
        );
    });

    // The operator removes the leftovers. Capacity stays retained until the
    // service restarts, because the service cannot confirm the removal.
    drop(pin);
    std::fs::remove_dir_all(&bundle).unwrap();
    assert!(native_leftovers().is_empty(), "{:?}", native_leftovers());
    let (_, health) = server.get("/v1/health");
    assert_eq!(health["status"], "degraded", "{health}");
    assert_eq!(health["quarantined"], 1, "{health}");
    assert_eq!(health["in_flight"], 1, "{health}");
    let (status, body) = server.post("/v1/executions", &echo);
    assert_eq!(
        (status, body["outcome"].as_str()),
        (200, Some("succeeded")),
        "{body}"
    );

    let (status, log) = server.stop();
    assert!(!status.success(), "{log}");
    assert!(
        log.contains("isolyn: stopped drained=true quarantined=1"),
        "{log}"
    );
    eprintln!(
        "native scratch removal fault: {}",
        failed["error"]["message"]
    );
}
