use std::thread;

use sha2::{Digest, Sha256};

use super::*;
use crate::{IsolationBoundary, Outcome};

fn worker(wasm: &[u8]) -> Worker {
    let mut worker = WasmtimeExecutor::new().unwrap();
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

fn completed(report: Report) -> WasmExecution {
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
        execution: Err(BackendError::Wasmtime(CheckedWasmtimeError::Execution(
            WasmtimeError::CleanupFailed {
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
        WasmtimeError::Runtime(error).to_string(),
        "Wasmtime error: instantiation failed: guest linear memory limit exceeded"
    );
}

/// Random policies and requests checked against a reference predicate written
/// from the policy rules, not from `check_candidate`: no request may select a
/// runtime the policy, profile, ceilings or requirements exclude, and an
/// eligible runtime is never refused.
#[test]
fn random_requests_select_exactly_the_first_eligible_runtime() {
    use crate::backend::{ArtifactKind, Interruption, MemoryAccounting};
    use crate::test_rng::{Rng, for_each_seed};

    /// Three in four draws ask for what the Wasmtime profile provides, so
    /// eligible requests are common enough to exercise every other rule.
    fn requirement(rng: &mut Rng, profile: &BackendCapabilities) -> Requirement {
        if rng.chance(3, 4) {
            let supported = [
                Requirement::Artifact(profile.artifact),
                Requirement::Isolation(profile.isolation),
                Requirement::Memory(profile.memory),
                Requirement::Deadline(profile.deadline),
                Requirement::Cancellation(profile.cancellation),
                Requirement::Network(profile.network),
                Requirement::HostFilesystem(profile.host_filesystem),
            ];
            return *rng.pick(&supported);
        }
        let access = *rng.pick(&[Access::Denied, Access::SandboxLocal, Access::Allowed]);
        let interruption =
            *rng.pick(&[Interruption::Cooperative, Interruption::SupervisorEnforced]);
        match rng.below(7) {
            0 => Requirement::Artifact(*rng.pick(&[
                ArtifactKind::WasiPreview1,
                ArtifactKind::OciBundle,
                ArtifactKind::LinuxStaticElf,
            ])),
            1 => Requirement::Isolation(*rng.pick(&[
                IsolationBoundary::InProcessWasm,
                IsolationBoundary::GvisorSandbox,
            ])),
            2 => Requirement::Memory(*rng.pick(&[
                MemoryAccounting::GuestLinearMemory,
                MemoryAccounting::WorkloadCgroupMemory,
                MemoryAccounting::HostResidentMemory,
            ])),
            3 => Requirement::Deadline(interruption),
            4 => Requirement::Cancellation(interruption),
            5 => Requirement::Network(access),
            _ => Requirement::HostFilesystem(access),
        }
    }

    fn same_kind(a: Requirement, b: Requirement) -> bool {
        std::mem::discriminant(&a) == std::mem::discriminant(&b)
    }

    fn near(rng: &mut Rng, values: &[usize]) -> usize {
        let base = *rng.pick(values);
        match rng.below(3) {
            0 => base.saturating_sub(1),
            1 => base,
            _ => base + 1,
        }
    }

    /// Half inside both bounds, half at a boundary or one past it.
    fn limit(rng: &mut Rng, ceiling: usize, most: usize) -> usize {
        let bound = ceiling.min(most);
        if bound > 0 && rng.chance(1, 2) {
            1 + rng.below(bound)
        } else {
            near(rng, &[0, ceiling, most])
        }
    }

    let mut engine = engine(0, 1, 1);
    let profile = engine.profile(Runtime::Wasmtime).unwrap();
    let max = profile.limits;
    let inputs = [
        Vec::new(),
        b"hello".to_vec(),
        vec![0; profile.max_input_bytes],
        vec![0; profile.max_input_bytes + 1],
    ];
    let priorities: [&[Runtime]; 5] = [
        &[],
        &[Runtime::Wasmtime],
        &[Runtime::Gvisor],
        &[Runtime::Wasmtime, Runtime::Gvisor],
        &[Runtime::Gvisor, Runtime::Wasmtime],
    ];

    let mut selected = 0;
    for_each_seed(
        "random_requests_select_exactly_the_first_eligible_runtime",
        |rng| {
            for _ in 0..2_000 {
                let priority = *rng.pick(&priorities);
                let mut operator: Vec<Requirement> = Vec::new();
                for _ in 0..rng.below(4) {
                    let candidate = requirement(rng, &profile);
                    if !operator.iter().any(|&r| same_kind(r, candidate)) {
                        operator.push(candidate);
                    }
                }
                let ceilings = Limits {
                    timeout: Duration::from_millis(near(
                        rng,
                        &[1, 1_000, max.timeout.as_millis() as usize],
                    ) as u64),
                    memory_bytes: near(rng, &[1 << 20, max.memory_bytes]),
                    output_bytes: near(rng, &[1, max.output_bytes]),
                };
                let loopback = rng.chance(1, 2);
                engine.policy = Policy::new(priority, &operator, ceilings, loopback).unwrap();

                let requested: Vec<Requirement> = (0..rng.below(9))
                    .map(|_| requirement(rng, &profile))
                    .collect();
                let limits = Limits {
                    timeout: Duration::from_millis(limit(
                        rng,
                        ceilings.timeout.as_millis() as usize,
                        max.timeout.as_millis() as usize,
                    ) as u64),
                    memory_bytes: limit(rng, ceilings.memory_bytes, max.memory_bytes),
                    output_bytes: limit(rng, ceilings.output_bytes, max.output_bytes),
                };
                let preference = *rng.pick(&[
                    Preference::Auto,
                    Preference::Explicit(Runtime::Wasmtime),
                    Preference::Explicit(Runtime::Gvisor),
                ]);
                let request = Request {
                    workload: "echo",
                    preference,
                    input: rng.pick(&inputs).clone(),
                    limits,
                    requirements: &requested,
                    cancellation: None,
                };

                // The reference: merge, then the first runtime in priority order
                // that passes every rule.
                let mut merged = operator.clone();
                let mut conflict = false;
                for &r in &requested {
                    match merged.iter().find(|&&m| same_kind(m, r)) {
                        Some(&m) if m != r => conflict = true,
                        Some(_) => {}
                        None => merged.push(r),
                    }
                }
                let eligible = |runtime: Runtime| {
                    let Some(profile) = engine.profile(runtime) else {
                        return false;
                    };
                    (preference == Preference::Auto || preference == Preference::Explicit(runtime))
                    && runtime == Runtime::Wasmtime // the only registered variant
                    && profile.host_filesystem == Access::Denied
                    && (profile.network == Access::Denied
                        || (profile.network == Access::SandboxLocal && loopback))
                    && merged.iter().all(|&r| profile.supports(r))
                    && !limits.timeout.is_zero()
                    && limits.timeout <= ceilings.timeout.min(profile.limits.timeout)
                    && limits.memory_bytes <= ceilings.memory_bytes.min(profile.limits.memory_bytes)
                    && limits.output_bytes <= ceilings.output_bytes.min(profile.limits.output_bytes)
                    && request.input.len() <= profile.max_input_bytes
                };

                let context = format!(
                    "{priority:?} {operator:?} {ceilings:?} {loopback} {requested:?} {limits:?} {preference:?} input={}",
                    request.input.len()
                );
                match engine.select(&request) {
                    Err(EngineError::TooManyRequirements) => {
                        assert!(requested.len() > 7, "{context}")
                    }
                    Err(EngineError::ConflictingRequirements(..)) => {
                        assert!(requested.len() <= 7 && conflict, "{context}")
                    }
                    Ok(decision) => {
                        assert!(requested.len() <= 7 && !conflict, "{context}");
                        let expected = priority.iter().copied().find(|&r| eligible(r));
                        assert_eq!(decision.selected, expected, "{context} {decision:?}");
                        selected += usize::from(expected.is_some());
                        for candidate in decision.candidates {
                            assert_eq!(
                                candidate.status == CandidateStatus::Selected,
                                Some(candidate.runtime) == expected,
                                "{context} {decision:?}"
                            );
                        }
                    }
                    Err(error) => panic!("{context}: {error:?}"),
                }
            }
        },
    );
    // Coverage across all seeds, so an unlucky extra seed cannot fail it.
    assert!(selected >= 200, "only {selected} eligible requests");
}

/// Seeded stress: concurrent requests race cancellation at random offsets
/// against admission, queueing, execution and completion. Every call ends in
/// an allowed result, cancellation is prompt, and all capacity returns.
#[test]
fn random_cancellation_races_leave_capacity_whole() {
    use crate::test_rng::for_each_seed;

    let echo = wat::parse_str(include_str!("../../tests/fixtures/echo.wat")).unwrap();
    let spin = wat::parse_str(include_str!("../../tests/fixtures/write-then-spin.wat")).unwrap();
    let workers = (0..2)
        .map(|_| {
            let mut executor = WasmtimeExecutor::new().unwrap();
            executor
                .register("echo", &echo, Sha256::digest(&echo).into())
                .unwrap();
            executor
                .register("spin", &spin, Sha256::digest(&spin).into())
                .unwrap();
            Worker::Wasmtime(executor)
        })
        .collect();
    let policy = Policy::new(&[Runtime::Wasmtime], &[], Limits::default(), false).unwrap();
    let mut engine = Engine::new(policy, workers, NonZeroUsize::new(2).unwrap(), 2);
    for (name, wasm) in [("echo", &echo), ("spin", &spin)] {
        engine
            .register_workload(
                name,
                &[Variant {
                    runtime: Runtime::Wasmtime,
                    artifact: name,
                    digest: Sha256::digest(wasm).into(),
                }],
            )
            .unwrap();
    }

    for_each_seed("random_cancellation_races_leave_capacity_whole", |rng| {
        for _ in 0..3 {
            let plans: Vec<(&str, u64, Option<u64>)> = (0..8)
                .map(|_| {
                    let workload = *rng.pick(&["echo", "spin", "spin"]);
                    let timeout = 20 + rng.below(180) as u64;
                    let cancel_after = rng.chance(3, 4).then(|| rng.below(80) as u64);
                    (workload, timeout, cancel_after)
                })
                .collect();
            thread::scope(|scope| {
                for &(workload, timeout, cancel_after) in &plans {
                    let engine = &engine;
                    scope.spawn(move || {
                        let token = CancellationToken::default();
                        let started = Instant::now();
                        let (result, cancelled_at) = thread::scope(|inner| {
                            let canceller = cancel_after.map(|delay| {
                                let token = &token;
                                inner.spawn(move || {
                                    thread::sleep(Duration::from_millis(delay));
                                    token.cancel();
                                    Instant::now()
                                })
                            });
                            let result = engine.execute(Request {
                                workload,
                                preference: Preference::Auto,
                                input: b"x".to_vec(),
                                limits: Limits {
                                    timeout: Duration::from_millis(timeout),
                                    ..Limits::default()
                                },
                                requirements: &[],
                                cancellation: Some(&token),
                            });
                            let returned = Instant::now();
                            let cancelled_at = canceller.map(|c| c.join().unwrap());
                            (result.map(|r| (r, returned)), cancelled_at)
                        });
                        let context =
                            format!("{workload} timeout={timeout}ms cancel={cancel_after:?}");
                        let returned = match result {
                            Ok((report, returned)) => {
                                let outcome = report.outcome();
                                let allowed: &[Outcome] = match workload {
                                    "echo" => &[Outcome::Succeeded, Outcome::Cancelled],
                                    _ => &[Outcome::Cancelled, Outcome::TimedOut],
                                };
                                assert!(allowed.contains(&outcome), "{context}: {outcome:?}");
                                if outcome == Outcome::Cancelled {
                                    assert!(cancel_after.is_some(), "{context}");
                                }
                                returned
                            }
                            Err(EngineError::Cancelled) => {
                                assert!(cancel_after.is_some(), "{context}");
                                Instant::now()
                            }
                            Err(EngineError::QueueFull | EngineError::TimedOut) => Instant::now(),
                            Err(error) => panic!("{context}: {error:?}"),
                        };
                        // Nothing outlives its deadline, or its cancellation,
                        // by more than scheduling slack.
                        let slack = Duration::from_secs(1);
                        assert!(
                            returned <= started + Duration::from_millis(timeout) + slack,
                            "{context}: returned after {:?}",
                            returned - started
                        );
                        if let Some(at) = cancelled_at {
                            assert!(
                                returned <= at + slack,
                                "{context}: returned {:?} after cancellation",
                                returned.saturating_duration_since(at)
                            );
                        }
                    });
                }
            });
            let capacity = engine.capacity();
            assert_eq!(
                (
                    capacity.idle,
                    capacity.healthy,
                    capacity.in_flight,
                    capacity.queued,
                    capacity.quarantined
                ),
                ([2, 0], [2, 0], 0, 0, 0),
                "{plans:?}"
            );
        }
    });
}
