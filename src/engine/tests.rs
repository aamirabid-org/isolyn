use std::thread;

use sha2::{Digest, Sha256};

use super::*;
use crate::{IsolationBoundary, Outcome};

fn worker(wasm: &[u8]) -> Worker {
    let mut worker = Executor::new().unwrap();
    worker
        .register("wasm-echo", wasm, Sha256::digest(wasm).into())
        .unwrap();
    Worker::Wasmtime(worker)
}

fn engine(queued: usize, count: usize, global: usize) -> Engine {
    let wasm = wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap();
    let policy = Policy::new(
        &[Runtime::Gvisor, Runtime::Wasmtime],
        &[Requirement::HostFilesystem(Access::Denied)],
        Limits::default(),
        false,
    )
    .unwrap();
    let mut engine = Engine::new(
        policy,
        (0..count).map(|_| worker(&wasm)).collect(),
        NonZeroUsize::new(global).unwrap(),
        queued,
    );
    let variant = Variant {
        runtime: Runtime::Wasmtime,
        artifact: "wasm-echo",
        digest: Sha256::digest(&wasm).into(),
    };
    assert!(matches!(
        engine.register_workload(
            "echo",
            &[Variant {
                digest: [0; 32],
                ..variant
            }]
        ),
        Err(EngineError::InvalidVariant(Runtime::Wasmtime))
    ));
    engine.register_workload("echo", &[variant]).unwrap();
    assert!(matches!(
        engine.register_workload("echo", &[variant]),
        Err(EngineError::DuplicateWorkload)
    ));
    engine
}

fn request() -> Request<'static> {
    Request {
        workload: "echo",
        preference: Preference::Auto,
        input: b"hello".to_vec(),
        limits: Limits::default(),
        requirements: &[],
        cancellation: None,
    }
}

fn completed(report: Report) -> Execution {
    assert_eq!(report.decision.selected, Some(Runtime::Wasmtime));
    match report.execution.unwrap() {
        CompletedExecution::Wasmtime(execution) => execution,
        #[cfg(unix)]
        CompletedExecution::Gvisor(_) => panic!("unexpected runtime"),
    }
}

#[test]
fn selects_registered_runtime_and_explains_unavailable_and_policy_rejections() {
    let mut engine = engine(0, 1, 1);
    let decision = engine.select(&request()).unwrap();
    assert_eq!(decision.selected, Some(Runtime::Wasmtime));
    assert_eq!(decision.candidates[1].status, CandidateStatus::Unavailable);
    assert_eq!(
        completed(engine.execute(request()).unwrap()).stdout.bytes,
        b"hello"
    );

    let explicit = Request {
        preference: Preference::Explicit(Runtime::Gvisor),
        ..request()
    };
    let Err(EngineError::NoEligibleRuntime(decision)) = engine.execute(explicit) else {
        panic!("unavailable runtime ran")
    };
    assert_eq!(
        decision.candidates[0].status,
        CandidateStatus::ExcludedByPreference
    );
    assert_eq!(decision.candidates[1].status, CandidateStatus::Unavailable);

    let isolation = Requirement::Isolation(IsolationBoundary::GvisorSandbox);
    let decision = engine
        .select(&Request {
            requirements: &[isolation],
            ..request()
        })
        .unwrap();
    assert_eq!(decision.selected, None);
    assert_eq!(
        decision.candidates[0].status,
        CandidateStatus::Unsupported(isolation)
    );
    assert!(matches!(
        engine.select(&Request {
            requirements: &[Requirement::HostFilesystem(Access::Allowed)],
            ..request()
        }),
        Err(EngineError::ConflictingRequirements(_, _))
    ));
    assert!(matches!(
        engine.select(&Request {
            workload: "missing",
            ..request()
        }),
        Err(EngineError::UnknownWorkload)
    ));

    engine.policy.ceilings.output_bytes = 2;
    let decision = engine.select(&request()).unwrap();
    assert_eq!(
        decision.candidates[0].status,
        CandidateStatus::InvalidLimits
    );
    engine.policy.priority.clear();
    let decision = engine
        .select(&Request {
            preference: Preference::Explicit(Runtime::Wasmtime),
            ..request()
        })
        .unwrap();
    assert_eq!(
        decision.candidates[0].status,
        CandidateStatus::DisabledByPolicy
    );
}

#[test]
fn queue_rejects_overflow_and_removes_expired_or_cancelled_requests() {
    let engine = engine(1, 2, 1);
    let lease = engine
        .acquire(
            Runtime::Wasmtime,
            Instant::now() + Duration::from_secs(1),
            None,
        )
        .unwrap();
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let waiting = scope.spawn(|| {
            engine.execute(Request {
                cancellation: Some(&cancel),
                ..request()
            })
        });
        let until = Instant::now() + Duration::from_secs(2);
        while engine.lock_admission().queued() == 0 {
            assert!(Instant::now() < until, "request never queued");
            thread::sleep(Duration::from_millis(1));
        }
        assert!(matches!(
            engine.execute(request()),
            Err(EngineError::QueueFull)
        ));
        cancel.cancel();
        assert!(matches!(
            waiting.join().unwrap(),
            Err(EngineError::Cancelled)
        ));
    });
    assert_eq!(engine.lock_admission().queued(), 0);
    let short = Limits {
        timeout: Duration::from_millis(25),
        ..Limits::default()
    };
    assert!(matches!(
        engine.execute(Request {
            limits: short,
            ..request()
        }),
        Err(EngineError::TimedOut)
    ));
    assert_eq!(engine.lock_admission().queued(), 0);
    lease.recycle();
    assert_eq!(
        completed(engine.execute(request()).unwrap()).outcome,
        Outcome::Succeeded
    );
}

#[test]
fn per_runtime_capacity_and_unconfirmed_cleanup_keep_slots_charged() {
    let engine = engine(0, 1, 2);
    let lease = engine
        .acquire(
            Runtime::Wasmtime,
            Instant::now() + Duration::from_secs(1),
            None,
        )
        .unwrap();
    assert!(matches!(
        engine.execute(request()),
        Err(EngineError::QueueFull)
    ));
    drop(lease);
    assert!(matches!(
        engine.execute(request()),
        Err(EngineError::NoEligibleRuntime(Decision {
            selected: None,
            ..
        }))
    ));

    let engine = self::engine(0, 2, 1);
    let lease = engine
        .acquire(
            Runtime::Wasmtime,
            Instant::now() + Duration::from_secs(1),
            None,
        )
        .unwrap();
    assert_eq!(
        engine.capacity(),
        Capacity {
            idle: [1, 0],
            healthy: [2, 0],
            in_flight: 1,
            queued: 0,
            quarantined: 0,
            max_in_flight: 1,
            max_queued: 0,
        }
    );
    drop(lease);
    assert!(matches!(
        engine.execute(request()),
        Err(EngineError::CapacityQuarantined)
    ));
    assert_eq!(
        engine.capacity(),
        Capacity {
            idle: [1, 0],
            healthy: [1, 0],
            in_flight: 1,
            queued: 0,
            quarantined: 1,
            max_in_flight: 1,
            max_queued: 0,
        }
    );
}

#[test]
fn queued_execution_uses_its_original_start_and_returns_capacity() {
    let engine = engine(1, 1, 1);
    let lease = engine
        .acquire(
            Runtime::Wasmtime,
            Instant::now() + Duration::from_secs(1),
            None,
        )
        .unwrap();
    thread::scope(|scope| {
        let queued = scope.spawn(|| engine.execute(request()).unwrap());
        let until = Instant::now() + Duration::from_secs(2);
        while engine.lock_admission().queued() == 0 {
            assert!(Instant::now() < until, "request never queued");
            thread::sleep(Duration::from_millis(1));
        }
        thread::sleep(Duration::from_millis(20));
        lease.recycle();
        let report = queued.join().unwrap();
        let admission = report.admission_elapsed;
        assert!(admission >= Duration::from_millis(20));
        let run = completed(report);
        assert!(run.elapsed >= admission);
        assert_eq!(run.stdout.bytes, b"hello");
    });
    assert_eq!(engine.lock_admission().queued(), 0);
    assert_eq!(
        completed(engine.execute(request()).unwrap()).outcome,
        Outcome::Succeeded
    );
}

#[test]
fn queued_cancellation_wins_when_capacity_returns() {
    let engine = engine(1, 1, 1);
    let lease = engine
        .acquire(
            Runtime::Wasmtime,
            Instant::now() + Duration::from_secs(1),
            None,
        )
        .unwrap();
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let waiting = scope.spawn(|| {
            engine.execute(Request {
                cancellation: Some(&cancel),
                ..request()
            })
        });
        let until = Instant::now() + Duration::from_secs(2);
        while engine.lock_admission().queued() == 0 {
            assert!(Instant::now() < until, "request never queued");
            thread::sleep(Duration::from_millis(1));
        }
        cancel.cancel();
        lease.recycle();
        assert!(matches!(
            waiting.join().unwrap(),
            Err(EngineError::Cancelled)
        ));
    });
    assert_eq!(engine.lock_admission().queued(), 0);
    assert!(matches!(
        engine.acquire(Runtime::Wasmtime, Instant::now(), Some(&cancel)),
        Err(EngineError::TimedOut)
    ));
    assert_eq!(
        completed(engine.execute(request()).unwrap()).stdout.bytes,
        b"hello"
    );
}

#[test]
fn completed_execution_accessors_match_the_runtime_result() {
    let engine = engine(0, 1, 1);
    let report = engine.execute(request()).unwrap();
    assert_eq!(report.outcome(), Outcome::Succeeded);
    let execution = report.execution.as_ref().unwrap();
    assert_eq!(execution.runtime(), Runtime::Wasmtime);
    let CompletedExecution::Wasmtime(inner) = execution else {
        panic!("unexpected runtime");
    };
    assert_eq!(execution.artifact_digest(), inner.artifact_digest);
    assert_eq!(execution.outcome(), inner.outcome);
    assert_eq!(execution.exit_code(), inner.exit_code);
    assert_eq!(execution.stdout(), &inner.stdout);
    assert_eq!(execution.stderr(), &inner.stderr);
    assert_eq!(execution.elapsed(), inner.elapsed);
    assert!(execution.diagnostic().is_none());

    let failed = Report {
        decision: report.decision,
        admission_elapsed: report.admission_elapsed,
        execution: Err(BackendError::Wasmtime(CheckedExecutionError::Execution(
            ExecutionError::CleanupFailed {
                original: Outcome::Succeeded,
            },
        ))),
    };
    assert_eq!(failed.outcome(), Outcome::InfrastructureError);
}

#[test]
fn runtime_errors_keep_every_cause_without_exposing_wasmtime() {
    let source =
        wasmtime::Error::msg("guest linear memory limit exceeded").context("instantiation failed");
    let error = crate::RuntimeError::from_wasmtime(&source);
    assert_eq!(error.message(), "instantiation failed");
    assert_eq!(
        error.chain().collect::<Vec<_>>(),
        ["instantiation failed", "guest linear memory limit exceeded"]
    );
    assert_eq!(
        error.to_string(),
        "instantiation failed: guest linear memory limit exceeded"
    );
    assert_eq!(
        ExecutionError::Runtime(error).to_string(),
        "Wasmtime error: instantiation failed: guest linear memory limit exceeded"
    );
}
