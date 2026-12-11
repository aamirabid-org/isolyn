#![cfg(unix)]

#[path = "gvisor/native_verification.rs"]
mod native_verification;

use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{CancellationToken, Limits, Outcome, gvisor::GvisorExecutor};
use sha2::{Digest, Sha256};

fn setting(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os(name).expect(name))
}

fn native_executor() -> GvisorExecutor {
    assert_eq!(
        (std::env::consts::OS, std::env::consts::ARCH),
        ("linux", "x86_64")
    );
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let mut executor = GvisorExecutor::open(
        &setting("ISOLYN_RUNSC_DIR"),
        &setting("ISOLYN_GVISOR_SCRATCH"),
        &setting("ISOLYN_GVISOR_CGROUP"),
    )
    .unwrap();
    let elf = std::fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap();
    executor
        .register("echo", &elf, Sha256::digest(&elf).into())
        .unwrap();
    executor
}

fn native_limits() -> Limits {
    Limits {
        timeout: Duration::from_secs(10),
        memory_bytes: 128 * 1024 * 1024,
        ..Limits::default()
    }
}

fn assert_clean() {
    let check = |root: &Path| {
        let leftovers: Vec<_> = std::fs::read_dir(root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .filter(|name| name.to_string_lossy().starts_with("isolyn-"))
            .collect();
        assert!(leftovers.is_empty(), "{root:?}: {leftovers:?}");
    };
    check(&setting("ISOLYN_GVISOR_SCRATCH"));
    check(&setting("ISOLYN_GVISOR_CGROUP"));
}

/// Copies the pinned release beside the original. The exact copy opens, which
/// shows the copy passes the ownership checks. Changing one byte of a companion
/// binary, or adding an unexpected file, is then refused before anything runs.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_launcher_refuses_a_modified_or_extended_runtime_release() {
    use isolyn::gvisor::GvisorError;
    use std::os::unix::fs::DirBuilderExt;

    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let release = setting("ISOLYN_RUNSC_DIR");
    let open = |dir: &Path| {
        GvisorExecutor::open(
            dir,
            &setting("ISOLYN_GVISOR_SCRATCH"),
            &setting("ISOLYN_GVISOR_CGROUP"),
        )
        .map(drop)
    };
    let copy = tempfile::Builder::new()
        .prefix("tampered-release")
        .tempdir_in(release.parent().unwrap())
        .unwrap();
    let copy_dir = copy.path().canonicalize().unwrap();
    std::fs::DirBuilder::new()
        .mode(0o755)
        .create(copy_dir.join("gvisor-bin"))
        .unwrap();
    std::fs::copy(release.join("runsc"), copy_dir.join("runsc")).unwrap();
    for entry in std::fs::read_dir(release.join("gvisor-bin")).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(
            entry.path(),
            copy_dir.join("gvisor-bin").join(entry.file_name()),
        )
        .unwrap();
    }
    open(&copy_dir).expect("an exact copy of the pinned release opens");

    let netgofer = copy_dir.join("gvisor-bin/runsc-netgofer");
    let original = std::fs::read(&netgofer).unwrap();
    let mut changed = original.clone();
    let middle = changed.len() / 2;
    changed[middle] ^= 1;
    std::fs::write(&netgofer, &changed).unwrap();
    assert!(matches!(
        open(&copy_dir),
        Err(GvisorError::IntegrityMismatch)
    ));

    std::fs::write(&netgofer, &original).unwrap();
    open(&copy_dir).unwrap();
    std::fs::write(copy_dir.join("gvisor-bin/extra"), b"#!/bin/sh\n").unwrap();
    assert!(matches!(
        open(&copy_dir),
        Err(GvisorError::IntegrityMismatch)
    ));
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn registered_native_echo_runs_and_cleans_up() {
    let mut executor = native_executor();
    let limits = native_limits();
    let echo = executor
        .execute_checked("echo", b"native\0echo".to_vec(), limits, &[], None)
        .unwrap();
    assert_eq!(echo.outcome, Outcome::Succeeded, "{echo:?}");
    assert_eq!(echo.exit_code, Some(0));
    assert_eq!(echo.stdout.bytes, b"native\0echo");
    assert!(echo.stderr.bytes.is_empty());
    assert_clean();

    for code in [0, 1, 42, 127, 128, 255].into_iter().cycle().take(18) {
        let result = executor
            .execute_checked("echo", vec![4, code], limits, &[], None)
            .unwrap();
        let expected = if code == 0 {
            Outcome::Succeeded
        } else {
            Outcome::GuestFailed
        };
        assert_eq!(result.outcome, expected, "{result:?}");
        assert_eq!(result.exit_code, Some(i32::from(code)));
        assert_eq!(result.stdout.bytes, b"out");
        assert_eq!(result.stderr.bytes, b"err");
        assert_clean();
    }

    let signal = executor
        .execute_checked("echo", vec![5], limits, &[], None)
        .unwrap();
    assert_eq!(signal.outcome, Outcome::GuestFailed, "{signal:?}");
    assert_eq!(signal.exit_code, Some(128 + 4));
    assert_clean();

    let limits = Limits {
        timeout: Duration::from_secs(5),
        ..limits
    };
    let interrupted = executor
        .execute_checked("echo", b"\0".to_vec(), limits, &[], None)
        .unwrap();
    assert_eq!(interrupted.outcome, Outcome::TimedOut, "{interrupted:?}");
    assert_eq!(interrupted.stdout.bytes, b"ready");
    assert_eq!(interrupted.exit_code, None);
    assert_clean();

    let limits = Limits {
        output_bytes: 2,
        ..limits
    };
    let after = executor
        .execute_checked("echo", b"fresh".to_vec(), limits, &[], None)
        .unwrap();
    assert_eq!(after.outcome, Outcome::Succeeded, "{after:?}");
    assert_eq!(after.stdout.bytes, b"fr");
    assert!(after.stdout.truncated);
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_filesystem_and_worker_endpoints_are_denied() {
    let mut executor = native_executor();
    assert!(Path::new("/etc/passwd").is_file());
    let file_probe = executor
        .execute_checked("echo", vec![1], native_limits(), &[], None)
        .unwrap();
    assert_eq!(file_probe.outcome, Outcome::Succeeded, "{file_probe:?}");
    assert_eq!(file_probe.exit_code, Some(0));
    assert_clean();

    for address in [Ipv4Addr::LOCALHOST, Ipv4Addr::new(192, 0, 2, 2)] {
        let listener = TcpListener::bind((address, 0)).unwrap();
        let endpoint = listener.local_addr().unwrap();
        let probe = TcpStream::connect_timeout(&endpoint, Duration::from_secs(1)).unwrap();
        let (accepted, _) = listener.accept().unwrap();
        drop((probe, accepted));
        let mut input = vec![2];
        input.extend_from_slice(&endpoint.port().to_be_bytes());
        input.extend_from_slice(&address.octets());
        let result = executor
            .execute_checked("echo", input, native_limits(), &[], None)
            .unwrap();
        assert_eq!(result.outcome, Outcome::Succeeded, "{endpoint}: {result:?}");
        assert_eq!(result.exit_code, Some(0));
        assert_clean();
        eprintln!("Worker reached {endpoint}; guest TCP connection was denied");
    }
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_cgroup_bounds_memory_and_recovers_after_oom() {
    let mut executor = native_executor();
    let result = executor
        .execute_checked("echo", vec![3], native_limits(), &[], None)
        .unwrap();
    assert_eq!(result.outcome, Outcome::ResourceExhausted, "{result:?}");
    assert_clean();
    let result = executor
        .execute_checked("echo", b"reused".to_vec(), native_limits(), &[], None)
        .unwrap();
    assert_eq!(result.outcome, Outcome::Succeeded, "{result:?}");
    assert_eq!(result.stdout.bytes, b"reused");
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_active_cancellation_stops_work_and_cleans_up() {
    let mut executor = native_executor();
    let cancel = CancellationToken::default();
    let result = thread::scope(|scope| {
        scope.spawn(|| {
            thread::sleep(Duration::from_secs(2));
            cancel.cancel();
        });
        executor
            .execute_checked("echo", vec![0], native_limits(), &[], Some(&cancel))
            .unwrap()
    });
    assert_eq!(result.outcome, Outcome::Cancelled, "{result:?}");
    assert_eq!(result.stdout.bytes, b"ready");
    assert_eq!(result.exit_code, None);
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn wasm_and_native_echo_share_result_semantics() {
    let mut native = native_executor();
    let mut wasm = WasmtimeExecutor::new().unwrap();
    let module = wat::parse_str(include_str!("fixtures/echo.wat")).unwrap();
    wasm.register("echo", &module, Sha256::digest(&module).into())
        .unwrap();
    let payload = b"benchmark\0input";
    let wasm_limits = Limits {
        output_bytes: 6,
        ..Limits::default()
    };
    let native_limits = Limits {
        output_bytes: 6,
        ..native_limits()
    };
    let left = wasm.execute("echo", payload.to_vec(), wasm_limits).unwrap();
    let right = native
        .execute_checked("echo", payload.to_vec(), native_limits, &[], None)
        .unwrap();
    assert_eq!(left.outcome, Outcome::Succeeded);
    assert_eq!(right.outcome, left.outcome, "{right:?}");
    assert_eq!(right.exit_code, left.exit_code);
    assert_eq!(right.stdout.bytes, left.stdout.bytes);
    assert_eq!(right.stdout.truncated, left.stdout.truncated);
    assert_eq!(right.stderr.bytes, left.stderr.bytes);
    assert_eq!(right.stderr.truncated, left.stderr.truncated);
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn managed_selection_preserves_guarantees_and_guest_failure() {
    use std::num::NonZeroUsize;

    use isolyn::engine::{
        CandidateStatus, CompletedExecution, Engine, EngineError, Policy, Preference, Request,
        Runtime, Variant, Worker,
    };
    use isolyn::{Access, ArtifactKind, IsolationBoundary, MemoryAccounting, Requirement};

    let native = native_executor();
    let native_digest =
        Sha256::digest(std::fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap()).into();
    let mut wasm = WasmtimeExecutor::new().unwrap();
    let module = wat::parse_str(include_str!("fixtures/echo.wat")).unwrap();
    let wasm_digest = Sha256::digest(&module).into();
    wasm.register("echo", &module, wasm_digest).unwrap();
    let limits = Limits::default();
    let policy = Policy::new(&[Runtime::Gvisor, Runtime::Wasmtime], &[], limits, true).unwrap();
    let mut engine = Engine::new(
        policy,
        vec![Worker::Gvisor(native), Worker::Wasmtime(wasm)],
        NonZeroUsize::MIN,
        0,
    );
    engine
        .register_workload(
            "echo",
            &[
                Variant {
                    runtime: Runtime::Gvisor,
                    artifact: "echo",
                    digest: native_digest,
                },
                Variant {
                    runtime: Runtime::Wasmtime,
                    artifact: "echo",
                    digest: wasm_digest,
                },
            ],
        )
        .unwrap();

    let request = || Request {
        workload: "echo",
        preference: Preference::Auto,
        input: vec![4, 42],
        limits,
        requirements: &[],
        cancellation: None,
    };
    for _ in 0..16 {
        let decision = engine.select(&request()).unwrap();
        assert_eq!(decision.selected, Some(Runtime::Gvisor));
        assert_eq!(
            decision.candidates[0].status,
            CandidateStatus::LowerPriority
        );
        assert_eq!(decision.candidates[1].status, CandidateStatus::Selected);
    }
    let incompatible = [
        Requirement::Isolation(IsolationBoundary::GvisorSandbox),
        Requirement::Memory(MemoryAccounting::GuestLinearMemory),
    ];
    let decision = engine
        .select(&Request {
            requirements: &incompatible,
            ..request()
        })
        .unwrap();
    assert_eq!(decision.selected, None);
    for (candidate, reason) in decision.candidates.iter().zip(incompatible) {
        assert_eq!(candidate.status, CandidateStatus::Unsupported(reason));
    }
    let unsupported = [Requirement::Artifact(ArtifactKind::OciBundle)];
    for candidate in engine
        .select(&Request {
            requirements: &unsupported,
            ..request()
        })
        .unwrap()
        .candidates
    {
        assert_eq!(
            candidate.status,
            CandidateStatus::Unsupported(unsupported[0])
        );
    }
    let run = engine.execute(request()).unwrap();
    assert_eq!(run.decision.selected, Some(Runtime::Gvisor));
    let CompletedExecution::Gvisor(native) = run.execution.unwrap() else {
        panic!("guest failure changed runtime")
    };
    assert_eq!(native.outcome, Outcome::GuestFailed);
    assert_eq!(native.exit_code, Some(42));
    assert_clean();

    let denied = [Requirement::Network(Access::Denied)];
    let explicit = Request {
        preference: Preference::Explicit(Runtime::Gvisor),
        requirements: &denied,
        ..request()
    };
    assert!(matches!(
        engine.execute(explicit),
        Err(EngineError::NoEligibleRuntime(_))
    ));
    let run = engine
        .execute(Request {
            requirements: &denied,
            ..request()
        })
        .unwrap();
    assert_eq!(run.decision.selected, Some(Runtime::Wasmtime));
    let CompletedExecution::Wasmtime(wasm) = run.execution.unwrap() else {
        panic!("network denial changed")
    };
    assert_eq!(wasm.stdout.bytes, [4, 42]);
}
