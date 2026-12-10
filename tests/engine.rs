use std::sync::Barrier;
use std::thread;
use std::time::Duration;

use isolyn::{
    CancellationToken, ExecutionError, Executor, Limits, MAX_ARTIFACT_BYTES,
    MAX_ARTIFACT_NAME_BYTES, MAX_INPUT_BYTES, MAX_REGISTERED_ARTIFACTS, MAX_REGISTERED_WASM_BYTES,
    Outcome,
};
use sha2::{Digest, Sha256};

fn register(engine: &mut Executor, name: &str, wat: &str) {
    let wasm = wat::parse_str(wat).unwrap();
    engine
        .register(name, &wasm, Sha256::digest(&wasm).into())
        .unwrap();
}

fn echo(engine: &mut Executor) {
    register(engine, "echo", include_str!("fixtures/echo.wat"));
}

#[test]
fn registered_echo_has_fresh_streams_and_preserves_binary_input() {
    let mut engine = Executor::new().unwrap();
    echo(&mut engine);
    let input = [0, 255, 42].repeat(2_000);
    let first = engine
        .execute("echo", input.clone(), Limits::default())
        .unwrap();
    assert_eq!(first.outcome, Outcome::Succeeded);
    assert_eq!(first.exit_code, Some(0));
    assert_eq!(first.stdout.bytes, input);
    assert!(!first.stdout.truncated);
    assert!(first.stderr.bytes.is_empty());
    let second = engine.execute("echo", vec![], Limits::default()).unwrap();
    assert_eq!(second.outcome, Outcome::Succeeded);
    assert_eq!(second.artifact_digest, first.artifact_digest);
    assert!(second.stdout.bytes.is_empty());
}

#[test]
fn output_limit_retains_prefix_and_flags_only_discarded_bytes() {
    let mut engine = Executor::new().unwrap();
    echo(&mut engine);
    let limits = Limits {
        output_bytes: 3,
        ..Limits::default()
    };
    for (input, truncated) in [(b"abc".as_slice(), false), (b"abcd", true)] {
        let result = engine.execute("echo", input.to_vec(), limits).unwrap();
        assert_eq!(result.outcome, Outcome::Succeeded);
        assert_eq!(result.stdout.bytes, b"abc");
        assert_eq!(result.stdout.truncated, truncated);
        assert!(!result.stderr.truncated);
    }
    let result = engine
        .execute(
            "echo",
            b"a".to_vec(),
            Limits {
                output_bytes: 0,
                ..limits
            },
        )
        .unwrap();
    assert!(result.stdout.bytes.is_empty());
    assert!(result.stdout.truncated);
}

#[test]
fn stdout_and_stderr_share_the_retention_budget() {
    let mut engine = Executor::new().unwrap();
    register(
        &mut engine,
        "streams",
        r#"(module
          (import "wasi_snapshot_preview1" "fd_write"
            (func $write (param i32 i32 i32 i32) (result i32)))
          (memory (export "memory") 1)
          (data (i32.const 16) "abc")
          (func (export "_start")
            (i32.store (i32.const 0) (i32.const 16))
            (i32.store (i32.const 4) (i32.const 3))
            (if (call $write (i32.const 2) (i32.const 0) (i32.const 1) (i32.const 8))
              (then unreachable))
            (if (call $write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 8))
              (then unreachable))))"#,
    );
    let limits = Limits {
        output_bytes: 4,
        ..Limits::default()
    };
    let result = engine.execute("streams", vec![], limits).unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
    assert_eq!(result.stderr.bytes, b"abc");
    assert!(!result.stderr.truncated);
    assert_eq!(result.stdout.bytes, b"a");
    assert!(result.stdout.truncated);
}

#[test]
fn invalid_registration_and_request_are_rejected() {
    let mut engine = Executor::new().unwrap();
    let invalid = b"not a Wasm module";
    assert!(matches!(
        engine.register("echo", invalid, Sha256::digest(invalid).into()),
        Err(ExecutionError::InvalidArtifact(_))
    ));
    let wasm = wat::parse_str(include_str!("fixtures/echo.wat")).unwrap();
    assert!(matches!(
        engine.register("echo", &wasm, [0; 32]),
        Err(ExecutionError::DigestMismatch)
    ));
    assert!(matches!(
        engine.execute("echo", vec![], Limits::default()),
        Err(ExecutionError::UnknownArtifact)
    ));
    echo(&mut engine);
    assert!(matches!(
        engine.register("echo", &wasm, Sha256::digest(&wasm).into()),
        Err(ExecutionError::DuplicateArtifact)
    ));
    assert!(matches!(
        engine.execute("echo", vec![0; MAX_INPUT_BYTES + 1], Limits::default()),
        Err(ExecutionError::InputTooLarge)
    ));
    let limits = Limits {
        timeout: Duration::ZERO,
        ..Limits::default()
    };
    assert!(matches!(
        engine.execute("echo", vec![], limits),
        Err(ExecutionError::InvalidLimits)
    ));
}

#[test]
fn unsupported_imports_and_wrong_entrypoint_fail_registration() {
    let mut engine = Executor::new().unwrap();
    for source in [
        r#"(module (import "wasi:sockets/tcp" "connect" (func)) (func (export "_start")))"#,
        r#"(module (import "wasi_snapshot_preview1" "poll_oneoff" (func)) (func (export "_start")))"#,
        r#"(module (import "wasi_snapshot_preview1" "fd_read" (func)) (memory (export "memory") 1) (func (export "_start")))"#,
        r#"(module (import "wasi_snapshot_preview1" "proc_exit" (func (param i32))) (func (export "_start")))"#,
        r#"(module (func (export "_start") (param i32)))"#,
    ] {
        let wasm = wat::parse_str(source).unwrap();
        assert!(matches!(
            engine.register("invalid", &wasm, Sha256::digest(&wasm).into()),
            Err(ExecutionError::InvalidArtifact(_))
        ));
    }
}

#[test]
fn initial_memory_limit_rejects_echo_and_next_run_can_succeed() {
    let mut engine = Executor::new().unwrap();
    echo(&mut engine);
    let limits = Limits {
        memory_bytes: 65535,
        ..Limits::default()
    };
    let failed = engine.execute("echo", vec![], limits).unwrap();
    assert_eq!(failed.outcome, Outcome::ResourceExhausted);
    let succeeded = engine
        .execute("echo", b"ok".to_vec(), Limits::default())
        .unwrap();
    assert_eq!(succeeded.outcome, Outcome::Succeeded);
    assert_eq!(succeeded.stdout.bytes, b"ok");
}

#[test]
fn guest_exit_code_is_reported() {
    let mut engine = Executor::new().unwrap();
    register(
        &mut engine,
        "exit",
        r#"(module
        (import "wasi_snapshot_preview1" "proc_exit" (func $exit (param i32)))
        (memory (export "memory") 1)
        (func (export "_start") (call $exit (i32.const 7))))"#,
    );
    let run = engine.execute("exit", vec![], Limits::default()).unwrap();
    assert_eq!(run.outcome, Outcome::GuestFailed);
    assert_eq!(run.exit_code, Some(7));
}

#[test]
fn rejects_oversized_artifacts_and_bounds_registry_entries() {
    let mut engine = Executor::new().unwrap();
    let wasm = wat::parse_str(r#"(module (func (export "_start")))"#).unwrap();
    let digest = Sha256::digest(&wasm).into();
    let oversized = vec![0; MAX_ARTIFACT_BYTES + 1];
    assert!(matches!(
        engine.register("oversized", &oversized, [0; 32]),
        Err(ExecutionError::InvalidArtifact("oversized module"))
    ));
    assert!(matches!(
        engine.register(&"x".repeat(MAX_ARTIFACT_NAME_BYTES + 1), &wasm, digest),
        Err(ExecutionError::InvalidArtifact(
            "invalid artifact name length"
        ))
    ));
    for i in 0..MAX_REGISTERED_ARTIFACTS {
        engine.register(&i.to_string(), &wasm, digest).unwrap();
    }
    assert!(matches!(
        engine.register("extra", &wasm, digest),
        Err(ExecutionError::RegistryFull)
    ));
}

#[test]
fn registry_charges_only_successful_registrations_to_its_source_byte_budget() {
    let mut engine = Executor::new().unwrap();
    let mut wasm = wat::parse_str(r#"(module (func (export "_start")))"#).unwrap();
    // Pad a valid module to the exact per-artifact byte ceiling with a custom section.
    let payload = MAX_ARTIFACT_BYTES - wasm.len() - 5;
    wasm.push(0);
    for shift in [0, 7, 14, 21] {
        let continuation = if shift < 21 { 0x80 } else { 0 };
        wasm.push(((payload >> shift) & 0x7f) as u8 | continuation);
    }
    wasm.resize(MAX_ARTIFACT_BYTES, 0);
    assert!(matches!(
        engine.register("first", &wasm, [0; 32]),
        Err(ExecutionError::DigestMismatch)
    ));
    let digest = Sha256::digest(&wasm).into();
    for i in 0..MAX_REGISTERED_WASM_BYTES / MAX_ARTIFACT_BYTES {
        engine.register(&i.to_string(), &wasm, digest).unwrap();
    }
    assert!(matches!(
        engine.register("extra", &wasm, digest),
        Err(ExecutionError::RegistryFull)
    ));
}

#[test]
fn inclusive_input_ceiling_and_upper_request_limits() {
    let mut engine = Executor::new().unwrap();
    echo(&mut engine);
    let limits = Limits::default();
    let input = vec![b'a'; MAX_INPUT_BYTES];
    let result = engine.execute("echo", input, limits).unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
    assert_eq!(result.stdout.bytes, vec![b'a'; limits.output_bytes]);
    assert!(result.stdout.truncated);
    for excess in [
        Limits {
            timeout: limits.timeout + Duration::from_nanos(1),
            ..limits
        },
        Limits {
            memory_bytes: limits.memory_bytes + 1,
            ..limits
        },
        Limits {
            output_bytes: limits.output_bytes + 1,
            ..limits
        },
    ] {
        assert!(matches!(
            engine.execute("echo", vec![], excess),
            Err(ExecutionError::InvalidLimits)
        ));
    }
}

#[test]
fn trap_and_precancel_leave_the_executor_reusable() {
    let mut engine = Executor::new().unwrap();
    register(
        &mut engine,
        "trap",
        r#"(module (func (export "_start") unreachable))"#,
    );
    echo(&mut engine);
    let result = engine.execute("trap", vec![], Limits::default()).unwrap();
    assert_eq!(result.outcome, Outcome::GuestFailed);
    assert_eq!(result.exit_code, None);
    assert!(result.infrastructure_error.is_none());

    let signal = CancellationToken::default();
    signal.clone().cancel();
    let result = engine
        .execute_cancellable("echo", b"hidden".to_vec(), Limits::default(), &signal)
        .unwrap();
    assert_eq!(result.outcome, Outcome::Cancelled);
    assert!(result.stdout.bytes.is_empty());
    let result = engine
        .execute("echo", b"fresh".to_vec(), Limits::default())
        .unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
    assert_eq!(result.stdout.bytes, b"fresh");
}

#[test]
fn concurrent_executors_keep_streams_and_limits_separate() {
    let start = Barrier::new(4);
    thread::scope(|scope| {
        for worker in 0..4 {
            let start = &start;
            scope.spawn(move || {
                let mut engine = Executor::new().unwrap();
                echo(&mut engine);
                start.wait();
                for len in 1..=8 {
                    let limits = Limits {
                        output_bytes: len,
                        ..Limits::default()
                    };
                    let result = engine
                        .execute("echo", vec![worker; len + 1], limits)
                        .unwrap();
                    assert_eq!(result.outcome, Outcome::Succeeded);
                    assert_eq!(result.stdout.bytes, vec![worker; len]);
                    assert!(result.stdout.truncated);
                    assert!(result.stderr.bytes.is_empty());
                }
            });
        }
    });
}

fn require_disposable_linux() {
    assert_eq!(std::env::consts::OS, "linux", "requires Linux");
    assert_eq!(
        std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(),
        Ok("1"),
        "use a disposable Linux environment without secrets or production access"
    );
}

#[test]
#[ignore = "requires a disposable Linux environment"]
fn infinite_loop_times_out_and_next_run_succeeds() {
    require_disposable_linux();
    let mut engine = Executor::new().unwrap();
    echo(&mut engine);
    register(
        &mut engine,
        "loop",
        r#"(module (func (export "_start") (loop $spin (br $spin))))"#,
    );
    register(
        &mut engine,
        "initialization",
        r#"(module
          (func $init (loop $spin (br $spin)))
          (start $init)
          (func (export "_start")))"#,
    );
    let limits = Limits {
        timeout: Duration::from_millis(100),
        ..Limits::default()
    };
    for name in ["loop", "initialization"] {
        let run = engine.execute(name, vec![], limits).unwrap();
        assert_eq!(run.outcome, Outcome::TimedOut);
        assert!(run.elapsed < Duration::from_secs(2));
    }
    assert_eq!(
        engine
            .execute("echo", b"ok".to_vec(), Limits::default())
            .unwrap()
            .outcome,
        Outcome::Succeeded
    );
}

#[test]
#[ignore = "requires a disposable Linux environment"]
fn guest_memory_growth_traps_at_the_configured_limit() {
    require_disposable_linux();
    let mut engine = Executor::new().unwrap();
    register(
        &mut engine,
        "grow",
        r#"(module (memory 1)
        (func (export "_start") (drop (memory.grow (i32.const 1)))))"#,
    );
    let limits = Limits {
        memory_bytes: 65536,
        ..Limits::default()
    };
    assert_eq!(
        engine.execute("grow", vec![], limits).unwrap().outcome,
        Outcome::ResourceExhausted
    );
}

#[test]
#[ignore = "requires a disposable Linux environment"]
fn no_environment_directory_or_socket_is_available() {
    require_disposable_linux();
    let mut engine = Executor::new().unwrap();
    register(&mut engine, "probe", include_str!("fixtures/denied.wat"));
    let result = engine.execute("probe", vec![], Limits::default()).unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
}

#[test]
#[ignore = "requires a disposable Linux environment"]
fn cancelling_an_active_guest_does_not_interrupt_another_executor() {
    require_disposable_linux();
    let mut cancelled = Executor::new().unwrap();
    register(
        &mut cancelled,
        "spin",
        include_str!("fixtures/write-then-spin.wat"),
    );
    echo(&mut cancelled);
    let mut peer = Executor::new().unwrap();
    register(
        &mut peer,
        "spin",
        include_str!("fixtures/write-then-spin.wat"),
    );
    let cancellation = CancellationToken::default();
    let barrier = Barrier::new(3);
    thread::scope(|scope| {
        let killed = scope.spawn(|| {
            barrier.wait();
            cancelled
                .execute_cancellable("spin", vec![], Limits::default(), &cancellation)
                .unwrap()
        });
        let peer = scope.spawn(|| {
            let limits = Limits {
                timeout: Duration::from_millis(700),
                ..Limits::default()
            };
            barrier.wait();
            let result = peer.execute("spin", vec![], limits).unwrap();
            assert_eq!(result.outcome, Outcome::TimedOut);
            assert!(result.elapsed >= limits.timeout);
            assert_eq!(result.stdout.bytes, b"ready");
        });
        barrier.wait();
        thread::sleep(Duration::from_millis(200));
        cancellation.cancel();
        let result = killed.join().unwrap();
        assert_eq!(result.outcome, Outcome::Cancelled);
        assert_eq!(result.stdout.bytes, b"ready");
        assert!(result.elapsed < Duration::from_secs(2));
        peer.join().unwrap();
    });
    let result = cancelled
        .execute("echo", b"fresh".to_vec(), Limits::default())
        .unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded);
    assert_eq!(result.stdout.bytes, b"fresh");
}

#[test]
#[ignore = "requires a disposable Linux environment"]
fn managed_cancellation_releases_the_worker_for_the_next_request() {
    use std::num::NonZeroUsize;

    use isolyn::engine::{
        CompletedExecution, Engine, EngineError, Policy, Preference, Request, Runtime, Variant,
        Worker,
    };

    require_disposable_linux();
    let mut worker = Executor::new().unwrap();
    let mut digests = Vec::new();
    for (name, fixture) in [
        ("spin", include_str!("fixtures/write-then-spin.wat")),
        ("echo", include_str!("fixtures/echo.wat")),
    ] {
        let binary = wat::parse_str(fixture).unwrap();
        let digest = Sha256::digest(&binary).into();
        worker.register(name, &binary, digest).unwrap();
        digests.push((name, digest));
    }
    let policy = Policy::new(&[Runtime::Wasmtime], &[], Limits::default(), false).unwrap();
    let mut engine = Engine::new(policy, vec![Worker::Wasmtime(worker)], NonZeroUsize::MIN, 0);
    for (name, digest) in digests {
        engine
            .register_workload(
                name,
                &[Variant {
                    runtime: Runtime::Wasmtime,
                    artifact: name,
                    digest,
                }],
            )
            .unwrap();
    }

    let token = CancellationToken::default();
    let echo = || Request {
        workload: "echo",
        preference: Preference::Auto,
        limits: Limits::default(),
        input: b"fresh".to_vec(),
        requirements: &[],
        cancellation: None,
    };
    thread::scope(|scope| {
        let running = scope.spawn(|| {
            engine.execute(Request {
                workload: "spin",
                cancellation: Some(&token),
                ..echo()
            })
        });
        let until = std::time::Instant::now() + Duration::from_secs(2);
        loop {
            assert!(
                std::time::Instant::now() < until,
                "spin never took the worker"
            );
            if matches!(engine.execute(echo()), Err(EngineError::QueueFull)) {
                break;
            }
            thread::yield_now();
        }
        thread::sleep(Duration::from_millis(150));
        token.cancel();
        let run = match running.join().unwrap().unwrap().execution.unwrap() {
            CompletedExecution::Wasmtime(run) => run,
            #[cfg(unix)]
            CompletedExecution::Gvisor(_) => panic!("unexpected runtime"),
        };
        assert_eq!(run.outcome, Outcome::Cancelled);
        assert_eq!(run.stdout.bytes, b"ready");
    });
    let run = match engine.execute(echo()).unwrap().execution.unwrap() {
        CompletedExecution::Wasmtime(run) => run,
        #[cfg(unix)]
        CompletedExecution::Gvisor(_) => panic!("unexpected runtime"),
    };
    assert_eq!(run.outcome, Outcome::Succeeded);
    assert_eq!(run.stdout.bytes, b"fresh");
}
