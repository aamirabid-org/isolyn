use super::*;
use crate::{Access, Requirement};
use sha2::{Digest, Sha256};

/// Only an empty group is removed; one with children stays for the caller's
/// existence check to report, and a missing one is not an error.
#[test]
fn only_an_empty_workload_group_is_removed() {
    let root = tempfile::tempdir().unwrap();
    let empty = root.path().join("isolyn-empty");
    fs::create_dir(&empty).unwrap();
    checks::remove_empty_group(&empty).unwrap();
    assert!(!empty.exists());
    checks::remove_empty_group(&empty).unwrap();

    let pinned = root.path().join("isolyn-pinned");
    fs::create_dir_all(pinned.join("child")).unwrap();
    checks::remove_empty_group(&pinned).unwrap();
    assert!(pinned.join("child").exists());
}

#[test]
#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn availability_rejects_other_hosts_before_probing_paths() {
    let bogus = Path::new("/nonexistent");
    assert!(matches!(
        Launcher::open(bogus, bogus, bogus),
        Err(GvisorError::UnsupportedHost)
    ));
}

fn elf() -> Vec<u8> {
    let mut bytes = vec![0; 121];
    bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
    bytes[16..20].copy_from_slice(&[2, 0, 62, 0]);
    bytes[20] = 1;
    bytes[24..32].copy_from_slice(&0x400078u64.to_le_bytes());
    bytes[32] = 64;
    bytes[52] = 64;
    bytes[54] = 56;
    bytes[56] = 1;
    bytes[64] = 1;
    bytes[68] = 5;
    bytes[80..88].copy_from_slice(&0x400000u64.to_le_bytes());
    bytes[96] = 121;
    bytes[104] = 121;
    bytes
}

#[test]
fn registry_requires_static_amd64_and_verified_digest() {
    let mut executor = super::super::GvisorExecutor {
        backend: Launcher {
            runsc: "/nonexistent".into(),
            scratch: "/nonexistent".into(),
            cgroup_parent: "/nonexistent".into(),
            quarantined: false,
        },
        artifacts: Default::default(),
        registered_bytes: 0,
    };
    let mut bytes = elf();
    assert!(matches!(
        executor.register("echo", &bytes, [0; 32]),
        Err(GvisorError::IntegrityMismatch)
    ));
    assert!(matches!(
        artifact::validate(&bytes[..100]),
        Err(GvisorError::InvalidArtifact(_))
    ));
    let digest = Sha256::digest(&bytes).into();
    executor.register("echo", &bytes, digest).unwrap();
    bytes[64] = 3; // PT_INTERP
    assert!(matches!(
        executor.register("dynamic", &bytes, Sha256::digest(&bytes).into()),
        Err(GvisorError::InvalidArtifact(_))
    ));
    assert!(matches!(
        executor.execute_checked(
            "echo",
            vec![],
            PROFILE.limits,
            &[Requirement::Network(Access::Denied)],
            None
        ),
        Err(GvisorError::UnsupportedRequirement(_))
    ));
    let cancel = CancellationToken::default();
    cancel.cancel();
    let run = executor
        .execute_checked("echo", vec![], PROFILE.limits, &[], Some(&cancel))
        .unwrap();
    assert_eq!(run.outcome, Outcome::Cancelled);
    assert_eq!(run.artifact_digest, digest);
    assert!(run.stdout.bytes.is_empty());
}

/// A worker whose cleanup was not confirmed refuses every later execution
/// before it creates scratch, cgroups or runtime state, even when called
/// directly rather than through the engine. A pre-cancelled request would
/// otherwise return `Cancelled`, so the refusal comes first.
#[test]
fn quarantined_worker_refuses_every_later_execution() {
    let mut executor = super::super::GvisorExecutor {
        backend: Launcher {
            runsc: "/nonexistent".into(),
            scratch: "/nonexistent".into(),
            cgroup_parent: "/nonexistent".into(),
            quarantined: true,
        },
        artifacts: Default::default(),
        registered_bytes: 0,
    };
    let bytes = elf();
    executor
        .register("echo", &bytes, Sha256::digest(&bytes).into())
        .unwrap();
    assert!(executor.is_quarantined());
    let cancel = CancellationToken::default();
    cancel.cancel();
    for cancellation in [None, Some(&cancel)] {
        assert!(matches!(
            executor.execute_checked("echo", b"x".to_vec(), PROFILE.limits, &[], cancellation),
            Err(GvisorError::Quarantined)
        ));
    }
    assert!(executor.is_quarantined());
}

#[test]
fn oci_bundle_does_not_admit_caller_configuration() {
    let spec = workload_config("isolyn-test");
    let sandbox = sandbox_config("/isolyn/test", 64 * 1024 * 1024);
    assert_eq!(spec["process"]["args"], json!(["/workload"]));
    assert_eq!(spec["process"]["env"], json!([]));
    assert_eq!(spec["process"]["user"]["uid"], 65534);
    assert_eq!(spec["process"]["noNewPrivileges"], true);
    assert_eq!(spec["root"], json!({"path":"rootfs","readonly":true}));
    assert_eq!(spec["mounts"], json!([]));
    assert_eq!(
        spec["annotations"],
        json!({"io.kubernetes.cri.container-type": "container", "io.kubernetes.cri.sandbox-id": "isolyn-test"})
    );
    assert!(spec["linux"].get("cgroupsPath").is_none());
    assert!(sandbox.get("process").is_none());
    assert!(sandbox.get("root").is_none());
    assert!(sandbox.get("annotations").is_none());
    assert!(sandbox.get("hooks").is_none());
    assert_eq!(sandbox["linux"]["cgroupsPath"], "/isolyn/test");
    assert!(spec.get("hooks").is_none());
    assert_eq!(
        sandbox["linux"]["resources"]["memory"]["limit"],
        sandbox["linux"]["resources"]["memory"]["swap"]
    );
}

#[test]
fn scratch_mount_check_rejects_runsc_namespace_pins() {
    let bundle = Path::new("/run/test worker/isolyn-123");
    let mountinfo = br"423 412 0:5 net:[4026532343] /run/test\040worker/isolyn-123/state/null-netns rw shared:337 - nsfs nsfs rw";
    assert!(checks::has_mount(mountinfo, bundle));
    assert!(!checks::has_mount(
        mountinfo,
        Path::new("/run/test worker/isolyn-12")
    ));
    assert!(!checks::has_mount(
        mountinfo,
        Path::new("/run/other-worker/isolyn-123")
    ));
}

#[test]
fn cgroup_readback_rejects_missing_or_changed_controls() {
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path();
    for (name, contents) in [
        ("memory.max", "67108864\n"),
        ("memory.swap.max", "0\n"),
        ("cpu.max", "100000 100000\n"),
        ("pids.max", "128\n"),
        ("cgroup.kill", ""),
    ] {
        fs::write(p.join(name), contents).unwrap();
    }
    checks::controls(p, 64 * 1024 * 1024).unwrap();
    fs::write(p.join("memory.swap.max"), "max\n").unwrap();
    assert!(checks::controls(p, 64 * 1024 * 1024).is_err());
}

#[test]
fn capture_bounds_both_streams_and_timeout_reaps_a_control_process() {
    let (stdout, mut writer) = io::pipe().unwrap();
    use std::io::Write;
    writer.write_all(b"abc").unwrap();
    drop(writer);
    let mut stream = Some(stdout);
    let mut output = Vec::new();
    let mut remaining = 2;
    assert!(process::drain(&mut stream, &mut output, &mut remaining).unwrap());
    assert_eq!(output, b"ab");
    assert_eq!(remaining, 0);
    assert!(stream.is_none());

    let monitor = Monitor {
        deadline: Instant::now() + Duration::from_millis(100),
        cancellation: None,
    };
    let result = process::control(
        Command::new("/bin/sleep").arg("10"),
        "sleep",
        &monitor,
        || Ok(()),
    );
    assert!(matches!(result, Err(Abort::Interrupted(Outcome::TimedOut))));
}

#[test]
fn failed_control_command_reports_bounded_stderr() {
    let monitor = Monitor {
        deadline: Instant::now() + Duration::from_secs(2),
        cancellation: None,
    };
    let err = process::control(
        Command::new("/bin/sh").args(["-c", "printf '%05000d' 0 >&2; exit 7"]),
        "test",
        &monitor,
        || Ok(()),
    );
    let Err(Abort::Failure(GvisorError::RuntimeCommand {
        action,
        status,
        stderr,
    })) = err
    else {
        panic!("expected a command error");
    };
    assert_eq!(action, "test");
    assert_eq!(status.code(), Some(7));
    assert_eq!(stderr, "0".repeat(4096));
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn matched_runsc_benchmark() {
    use std::io::{BufWriter, Write};

    assert_eq!(
        (std::env::consts::OS, std::env::consts::ARCH),
        ("linux", "x86_64")
    );
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let setting = |name: &str| PathBuf::from(std::env::var_os(name).expect(name));
    let release = setting("ISOLYN_RUNSC_DIR");
    let scratch = setting("ISOLYN_GVISOR_SCRATCH");
    let cgroup = setting("ISOLYN_GVISOR_CGROUP");
    let elf = fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap();
    let digest = Sha256::digest(&elf).into();
    let mut isolyn = super::super::GvisorExecutor::open(&release, &scratch, &cgroup).unwrap();
    isolyn.register("echo", &elf, digest).unwrap();
    let mut direct = Launcher::open(&release, &scratch, &cgroup).unwrap();
    let (prepared, _) = direct.prepare(ArtifactKind::LinuxStaticElf, &elf).unwrap();
    let mut samples = BufWriter::new(fs::File::create(setting("ISOLYN_NATIVE_BENCHMARK")).unwrap());
    writeln!(samples, "path,trial,elapsed_ns").unwrap();
    let limits = crate::Limits {
        timeout: Duration::from_secs(10),
        memory_bytes: 128 * 1024 * 1024,
        ..crate::Limits::default()
    };
    let payload = [b'x'; 256];
    for trial in 0..=12 {
        for is_isolyn in [trial % 2 == 0, trial % 2 != 0] {
            let input = payload.to_vec();
            let started = Instant::now();
            let (label, outcome, code, stdout, stderr) = if is_isolyn {
                let run = isolyn
                    .execute_checked("echo", input, limits, &[], None)
                    .unwrap();
                ("isolyn", run.outcome, run.exit_code, run.stdout, run.stderr)
            } else {
                // Use the same runsc lifecycle, policy, cgroup checks and pipes
                // without the public executor's registration lookup or results.
                let run = direct
                    .execute(
                        &prepared,
                        Invocation {
                            input,
                            limits,
                            deadline: started + limits.timeout,
                            cancellation: None,
                        },
                    )
                    .unwrap();
                (
                    "direct_runsc",
                    run.outcome,
                    run.exit_code,
                    run.stdout,
                    run.stderr,
                )
            };
            let elapsed = started.elapsed().as_nanos();
            assert_eq!(outcome, Outcome::Succeeded);
            assert_eq!(code, Some(0));
            assert_eq!(stdout.bytes, payload);
            assert!(!stdout.truncated);
            assert!(stderr.bytes.is_empty());
            assert!(!stderr.truncated);
            if trial > 0 {
                writeln!(samples, "{label},{trial},{elapsed}").unwrap();
            }
        }
    }
    samples.flush().unwrap();
}

/// Native throughput at client concurrency 1, 2 and 4: the managed engine with
/// one or two gVisor workers, against the same number of direct launcher
/// threads, each with its own fresh sandbox per execution and the same cgroup
/// limits. The hosted runner has 2 vCPUs, which bounds every result.
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn concurrent_runsc_benchmark() {
    use std::io::{BufWriter, Write};
    use std::num::NonZeroUsize;
    use std::thread;

    use crate::engine::{Engine, Policy, Preference, Request, Runtime, Variant, Worker};

    const PER_CLIENT: usize = 6;
    const TRIALS: usize = 3;
    assert_eq!(std::env::var("ISOLYN_DISPOSABLE_LINUX").as_deref(), Ok("1"));
    let setting = |name: &str| PathBuf::from(std::env::var_os(name).expect(name));
    let release = setting("ISOLYN_RUNSC_DIR");
    let scratch = setting("ISOLYN_GVISOR_SCRATCH");
    let cgroup = setting("ISOLYN_GVISOR_CGROUP");
    let elf = fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap();
    let digest: [u8; 32] = Sha256::digest(&elf).into();
    let limits = crate::Limits {
        timeout: Duration::from_secs(10),
        memory_bytes: 128 * 1024 * 1024,
        ..crate::Limits::default()
    };
    let payload = [b'x'; 256];
    let check = |outcome: Outcome, stdout: &[u8]| {
        assert_eq!(outcome, Outcome::Succeeded);
        assert_eq!(stdout, payload);
    };

    let engine = |workers: usize| {
        let pool = (0..workers)
            .map(|_| {
                let mut executor =
                    super::super::GvisorExecutor::open(&release, &scratch, &cgroup).unwrap();
                executor.register("echo", &elf, digest).unwrap();
                Worker::Gvisor(executor)
            })
            .collect();
        let policy = Policy::new(&[Runtime::Gvisor], &[], limits, true).unwrap();
        let mut engine = Engine::new(policy, pool, NonZeroUsize::new(workers).unwrap(), 4);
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
        engine
    };
    let engines = [engine(1), engine(2)];
    let mut launchers: Vec<_> = (0..4)
        .map(|_| {
            let launcher = Launcher::open(&release, &scratch, &cgroup).unwrap();
            let (prepared, _) = launcher
                .prepare(ArtifactKind::LinuxStaticElf, &elf)
                .unwrap();
            (launcher, prepared)
        })
        .collect();

    let mut samples =
        BufWriter::new(fs::File::create(setting("ISOLYN_NATIVE_CONCURRENCY")).unwrap());
    writeln!(
        samples,
        "path,workers,concurrency,trial,executions,elapsed_ns"
    )
    .unwrap();
    for trial in 1..=TRIALS {
        for concurrency in [1, 2, 4] {
            // Rotate the order of the three paths between trials.
            for offset in 0..3 {
                let path = (trial + offset) % 3;
                let started = Instant::now();
                if path < 2 {
                    let engine = &engines[path];
                    thread::scope(|scope| {
                        for _ in 0..concurrency {
                            scope.spawn(|| {
                                for _ in 0..PER_CLIENT {
                                    let report = engine
                                        .execute(Request {
                                            workload: "echo",
                                            preference: Preference::Auto,
                                            input: payload.to_vec(),
                                            limits,
                                            requirements: &[],
                                            cancellation: None,
                                        })
                                        .unwrap();
                                    let execution = report.execution.unwrap();
                                    check(execution.outcome(), &execution.stdout().bytes);
                                }
                            });
                        }
                    });
                } else {
                    thread::scope(|scope| {
                        for (launcher, prepared) in launchers.iter_mut().take(concurrency) {
                            scope.spawn(move || {
                                for _ in 0..PER_CLIENT {
                                    let started = Instant::now();
                                    let run = launcher
                                        .execute(
                                            prepared,
                                            Invocation {
                                                input: payload.to_vec(),
                                                limits,
                                                deadline: started + limits.timeout,
                                                cancellation: None,
                                            },
                                        )
                                        .unwrap();
                                    check(run.outcome, &run.stdout.bytes);
                                }
                            });
                        }
                    });
                }
                let elapsed = started.elapsed().as_nanos();
                let (name, workers) = match path {
                    0 => ("engine", 1),
                    1 => ("engine", 2),
                    _ => ("direct_launcher", concurrency),
                };
                writeln!(
                    samples,
                    "{name},{workers},{concurrency},{trial},{},{elapsed}",
                    concurrency * PER_CLIENT
                )
                .unwrap();
            }
        }
    }
    samples.flush().unwrap();
}
