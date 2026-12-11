//! The same cases through the library, `isolyn run` and HTTP.

use crate::schema::*;
use crate::support::*;

pub(crate) enum Expected {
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

pub(crate) fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Succeeded => "succeeded",
        Outcome::GuestFailed => "guest_failed",
        Outcome::TimedOut => "timed_out",
        _ => unreachable!(),
    }
}

pub(crate) fn check_library(engine: &Engine, request: &Value, expected: &Expected) {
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

pub(crate) fn check_json(body: &Value, status: u16, expected: &Expected) {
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
fn published_examples_match_the_fixture_and_configuration_rules() {
    let wasm = wat::parse_str(FIXTURES[0].1).unwrap();
    assert_eq!(std::fs::read("docs/api/examples/echo.wasm").unwrap(), wasm);
    let (code, stderr) = check_config(Path::new("docs/api/examples/isolyn.toml"));
    assert_eq!(code, 0, "{stderr}");
}
