use std::fs;
use std::process::{Child, Command, Stdio};
use std::time::Instant;

use isolyn::gvisor::NativeExecution;

use super::*;

fn wait_for<T>(description: &str, mut observe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if let Some(value) = observe() {
            return value;
        }
        assert!(Instant::now() < deadline, "did not observe {description}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn counter(contents: &str, name: &str) -> u64 {
    contents
        .lines()
        .filter_map(|line| line.split_once(' '))
        .find_map(|(key, value)| (key == name).then(|| value.parse().unwrap()))
        .unwrap_or_else(|| panic!("missing {name} in {contents:?}"))
}

fn sample(group: &Path, file: &str) -> String {
    let value = fs::read_to_string(group.join(file)).unwrap();
    eprintln!("cgroup {} {file}: {:?}", group.display(), value.trim());
    value
}

fn active_group(other: Option<&Path>) -> PathBuf {
    let parent = setting("ISOLYN_GVISOR_CGROUP");
    let group = wait_for("new populated workload cgroup", || {
        fs::read_dir(&parent)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().as_encoded_bytes().starts_with(b"isolyn-"))
            .map(|entry| entry.path())
            .filter(|group| Some(group.as_path()) != other)
            .find(|group| {
                fs::read_to_string(group.join("cgroup.events"))
                    .is_ok_and(|events| counter(&events, "populated") == 1)
            })
    });
    // Let the spinning guest enter its application phase before adding pressure.
    let initial = usage(&group);
    wait_for("workload cgroup CPU progress", || {
        (usage(&group) >= initial + 150_000).then_some(())
    });
    group
}

fn usage(group: &Path) -> u64 {
    counter(
        &fs::read_to_string(group.join("cpu.stat")).unwrap(),
        "usage_usec",
    )
}

fn spin(worker: &mut GvisorExecutor, tag: u8, cancel: &CancellationToken) -> NativeExecution {
    worker
        .execute_checked("echo", vec![6, tag], native_limits(), &[], Some(cancel))
        .unwrap()
}

fn cancelled(result: NativeExecution, tag: u8) {
    assert_eq!(result.outcome, Outcome::Cancelled, "{result:?}");
    assert_eq!(result.exit_code, None);
    assert_eq!(result.stdout.bytes, [tag]);
    assert_eq!(result.stderr.bytes, [tag]);
    assert!(!result.stdout.truncated && !result.stderr.truncated);
}

fn probe(mode: &str, group: &Path) -> Child {
    Command::new(setting("ISOLYN_CGROUP_PRESSURE"))
        .env_clear()
        .env("ISOLYN_DISPOSABLE_LINUX", "1")
        .arg(mode)
        .arg(group.join("cgroup.procs"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn finish_probe(mut child: Child) {
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    eprintln!(
        "host pressure probe: {}",
        String::from_utf8_lossy(&output.stdout).trim()
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_workload_cgroup_throttles_cpu_under_host_pressure() {
    let mut worker = native_executor();
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let run = scope.spawn(|| spin(&mut worker, b'C', &cancel));
        let group = active_group(None);
        assert_eq!(sample(&group, "cpu.max").trim(), "100000 100000");
        let before = sample(&group, "cpu.stat");
        let child = probe("cpu", &group);
        let after = wait_for("CPU throttle counters to increase", || {
            let stats = fs::read_to_string(group.join("cpu.stat")).unwrap();
            (counter(&stats, "nr_throttled") > counter(&before, "nr_throttled")
                && counter(&stats, "throttled_usec") > counter(&before, "throttled_usec"))
            .then_some(stats)
        });
        eprintln!(
            "cgroup {} cpu.stat after pressure: {:?}",
            group.display(),
            after.trim()
        );

        // The guest and two host spinners demand about three CPUs against a
        // one-CPU quota. Usage over a sustained window must stay within the
        // quota, allowing two periods for window and period misalignment.
        let start = Instant::now();
        let first = fs::read_to_string(group.join("cpu.stat")).unwrap();
        thread::sleep(Duration::from_secs(1));
        let last = fs::read_to_string(group.join("cpu.stat")).unwrap();
        let window = u64::try_from(start.elapsed().as_micros()).unwrap();
        let delta = |name| counter(&last, name) - counter(&first, name);
        let (used, periods, throttled) = (
            delta("usage_usec"),
            delta("nr_periods"),
            delta("nr_throttled"),
        );
        eprintln!(
            "sustained CPU pressure: window_usec={window} usage_usec={used} \
             periods={periods} throttled_periods={throttled} throttled_usec={}",
            delta("throttled_usec")
        );
        assert!(used <= window + 200_000, "usage exceeded quota");
        assert!(throttled >= 5 && throttled * 2 >= periods);
        finish_probe(child);
        cancel.cancel();
        cancelled(run.join().unwrap(), b'C');
    });
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_workload_cgroup_rejects_host_forks_at_pid_cap() {
    let mut worker = native_executor();
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let run = scope.spawn(|| spin(&mut worker, b'P', &cancel));
        let group = active_group(None);
        assert_eq!(sample(&group, "pids.max").trim(), "128");
        let before = sample(&group, "pids.events");
        sample(&group, "pids.current");
        let child = probe("pids", &group);
        wait_for("PID limit event from host fork", || {
            let events = fs::read_to_string(group.join("pids.events")).unwrap();
            (counter(&events, "max") > counter(&before, "max")).then_some(())
        });
        sample(&group, "pids.events");
        assert_eq!(sample(&group, "pids.current").trim(), "128");
        finish_probe(child);
        assert!(
            sample(&group, "pids.current")
                .trim()
                .parse::<u64>()
                .unwrap()
                < 128
        );
        cancel.cancel();
        cancelled(run.join().unwrap(), b'P');
    });
    assert_clean();
}

#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn simultaneous_native_workers_keep_peer_cancellation_and_cleanup_separate() {
    let mut left = native_executor();
    let mut right = native_executor();
    let cancel_left = CancellationToken::default();
    let cancel_right = CancellationToken::default();
    thread::scope(|scope| {
        let first = scope.spawn(|| spin(&mut left, b'A', &cancel_left));
        let left_group = active_group(None);
        let second = scope.spawn(|| spin(&mut right, b'B', &cancel_right));
        let right_group = active_group(Some(&left_group));
        let left_usage = usage(&left_group);
        let right_usage = usage(&right_group);
        wait_for("simultaneous workload CPU progress", || {
            (usage(&left_group) > left_usage + 20_000 && usage(&right_group) > right_usage + 20_000)
                .then_some(())
        });
        sample(&left_group, "cpu.stat");
        sample(&right_group, "cpu.stat");
        eprintln!(
            "simultaneous native groups: {} and {}",
            left_group.display(),
            right_group.display()
        );

        cancel_left.cancel();
        cancelled(first.join().unwrap(), b'A');
        assert!(!left_group.exists());
        assert_eq!(
            counter(&sample(&right_group, "cgroup.events"), "populated"),
            1
        );
        let remaining = usage(&right_group);
        wait_for("uncancelled peer CPU progress", || {
            (usage(&right_group) > remaining + 20_000).then_some(())
        });
        sample(&right_group, "cpu.stat");
        cancel_right.cancel();
        cancelled(second.join().unwrap(), b'B');
        assert!(!right_group.exists());
    });
    assert_clean();

    for worker in [&mut left, &mut right] {
        let result = worker
            .execute_checked("echo", b"fresh".to_vec(), native_limits(), &[], None)
            .unwrap();
        assert_eq!(result.outcome, Outcome::Succeeded, "{result:?}");
        assert_eq!(result.stdout.bytes, b"fresh");
        assert!(result.stderr.bytes.is_empty());
        assert_clean();
    }
}

/// Inspects every host process in an active workload cgroup. The launcher
/// clears the environment and passes only the guest's pipes, so no worker
/// credential or file reaches the sandbox processes. Descriptors are compared
/// by device and inode, since runsc processes see paths in their own mount
/// namespaces: every regular file on a host filesystem must belong to the
/// bundle, the fixture or the runsc release, and no directory may be a host home or the worker's own root or
/// working directory. Identities and capabilities are printed as evidence of
/// the privileges runsc keeps.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_sandbox_processes_inherit_no_credentials_or_worker_files() {
    use std::collections::HashSet;
    use std::os::unix::fs::MetadataExt;

    fn identity(meta: &fs::Metadata) -> (u64, u64) {
        (meta.dev(), meta.ino())
    }
    fn tree(root: &Path, into: &mut HashSet<(u64, u64)>) {
        let meta = fs::symlink_metadata(root).unwrap();
        into.insert(identity(&meta));
        if meta.is_dir() {
            for entry in fs::read_dir(root).unwrap() {
                tree(&entry.unwrap().path(), into);
            }
        }
    }

    let mut worker = native_executor();
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let run = scope.spawn(|| spin(&mut worker, b'E', &cancel));
        let group = active_group(None);
        let mut granted = HashSet::new();
        tree(
            &setting("ISOLYN_GVISOR_SCRATCH").join(group.file_name().unwrap()),
            &mut granted,
        );
        tree(&setting("ISOLYN_RUNSC_DIR"), &mut granted);
        tree(&setting("ISOLYN_NATIVE_FIXTURE"), &mut granted);
        let host_devices: HashSet<u64> = ["/", "/root", "/home", "/var/lib", "/tmp"]
            .into_iter()
            .chain([setting("ISOLYN_GVISOR_SCRATCH").to_str().unwrap()])
            .filter_map(|path| fs::metadata(path).ok())
            .map(|meta| meta.dev())
            .collect();
        let mut forbidden_dirs = HashSet::new();
        for dir in ["/root", "/home", "/proc/self/root", "/proc/self/cwd"] {
            if let Ok(meta) = fs::metadata(dir) {
                forbidden_dirs.insert(identity(&meta));
            }
        }
        if let Ok(homes) = fs::read_dir("/home") {
            for home in homes.filter_map(Result::ok) {
                if let Ok(meta) = fs::metadata(home.path()) {
                    forbidden_dirs.insert(identity(&meta));
                }
            }
        }
        let pids: Vec<String> = fs::read_to_string(group.join("cgroup.procs"))
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect();
        assert!(!pids.is_empty());
        let sensitive = [
            "ISOLYN_", "GITHUB_", "ACTIONS_", "RUNNER_", "SUDO_", "SSH_", "AWS_",
        ];
        for pid in &pids {
            let proc = PathBuf::from("/proc").join(pid);
            let Ok(environ) = fs::read(proc.join("environ")) else {
                continue; // exited between listing and reading
            };
            let names: Vec<String> = environ
                .split(|&b| b == 0)
                .filter(|entry| !entry.is_empty())
                .map(|entry| {
                    let entry = String::from_utf8_lossy(entry);
                    entry.split('=').next().unwrap().to_owned()
                })
                .collect();
            for name in &names {
                let upper = name.to_ascii_uppercase();
                assert!(
                    !sensitive.iter().any(|prefix| upper.starts_with(prefix))
                        && !upper.contains("TOKEN")
                        && !upper.contains("SECRET")
                        && !upper.contains("PASSWORD"),
                    "pid {pid} inherited {name}"
                );
            }
            let mut targets = Vec::new();
            if let Ok(entries) = fs::read_dir(proc.join("fd")) {
                for entry in entries.filter_map(Result::ok) {
                    let Ok(target) = fs::read_link(entry.path()) else {
                        continue; // closed between listing and reading
                    };
                    let target = target.to_string_lossy().into_owned();
                    if let Ok(meta) = fs::metadata(entry.path()) {
                        if meta.is_file() && host_devices.contains(&meta.dev()) {
                            assert!(
                                granted.contains(&identity(&meta)),
                                "pid {pid} holds {target}, outside the bundle and runsc release"
                            );
                        } else if meta.is_dir() {
                            assert!(
                                !forbidden_dirs.contains(&identity(&meta)),
                                "pid {pid} holds the worker directory {target}"
                            );
                        }
                    }
                    targets.push(target);
                }
            }
            targets.sort();
            targets.dedup();
            let status = fs::read_to_string(proc.join("status")).unwrap_or_default();
            let field = |key: &str| {
                status
                    .lines()
                    .find_map(|line| line.strip_prefix(key))
                    .map_or("-", str::trim)
                    .to_owned()
            };
            let comm = fs::read_to_string(proc.join("comm")).unwrap_or_default();
            eprintln!(
                "sandbox process {pid} {}: uid {} cap_eff {} cap_bnd {} no_new_privs {} seccomp {} env {names:?} fds {targets:?}",
                comm.trim(),
                field("Uid:"),
                field("CapEff:"),
                field("CapBnd:"),
                field("NoNewPrivs:"),
                field("Seccomp:"),
            );
        }
        cancel.cancel();
        cancelled(run.join().unwrap(), b'E');
    });
    assert_clean();
}

/// Cancels native executions at points spread across sandbox creation,
/// start and the guest's first instructions. Every call ends as cancelled
/// within three seconds and leaves no bundle or cgroup behind.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_cancellation_during_startup_returns_promptly_and_cleans_up() {
    let mut worker = native_executor();
    for delay_ms in [0, 1, 5, 10, 20, 40, 80, 160] {
        let cancel = CancellationToken::default();
        let started = Instant::now();
        let result = thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(delay_ms));
                cancel.cancel();
            });
            worker
                .execute_checked("echo", vec![6, b'S'], native_limits(), &[], Some(&cancel))
                .unwrap()
        });
        let took = started.elapsed();
        eprintln!(
            "cancelled {delay_ms} ms after submission: {:?} after {took:?}",
            result.outcome
        );
        assert_eq!(result.outcome, Outcome::Cancelled, "{result:?}");
        assert!(took < Duration::from_secs(3), "{took:?}");
        assert_clean();
    }
}

/// The mechanism behind the intermittent native disconnect failure: runsc
/// creates the workload cgroup early in `runsc create`, and a cancellation
/// that stops `create` before runsc records the sandbox leaves a cgroup that
/// `runsc delete` does not know. Each run is cancelled as soon as the cgroup
/// appears, plus 0 to 1.4 ms, which lands inside that window. Every run must
/// end cancelled with nothing left behind and the worker still usable.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_cancellation_while_runsc_creates_the_cgroup_cleans_up() {
    let parent = setting("ISOLYN_GVISOR_CGROUP");
    let mut worker = native_executor();
    let mut unpopulated = 0;
    for run in 0..40u32 {
        let lag = Duration::from_micros(u64::from(run % 8) * 200);
        let cancel = CancellationToken::default();
        let (result, took) = thread::scope(|scope| {
            let execution = scope.spawn(|| {
                worker.execute_checked("echo", vec![6, b'C'], native_limits(), &[], Some(&cancel))
            });
            let deadline = Instant::now() + Duration::from_secs(5);
            let group = loop {
                let group = fs::read_dir(&parent)
                    .unwrap()
                    .filter_map(Result::ok)
                    .find(|entry| entry.file_name().as_encoded_bytes().starts_with(b"isolyn-"));
                if let Some(group) = group {
                    break group.path();
                }
                assert!(
                    Instant::now() < deadline,
                    "run {run}: no workload cgroup appeared"
                );
                std::hint::spin_loop();
            };
            let seen = Instant::now();
            while seen.elapsed() < lag {
                std::hint::spin_loop();
            }
            let events = fs::read_to_string(group.join("cgroup.events")).unwrap_or_default();
            if events.contains("populated 0") {
                unpopulated += 1;
            }
            let cancelled = Instant::now();
            cancel.cancel();
            (execution.join().unwrap(), cancelled.elapsed())
        });
        let result = result.unwrap_or_else(|error| {
            panic!("run {run} (cancelled {lag:?} after the cgroup appeared): {error:?}")
        });
        assert_eq!(result.outcome, Outcome::Cancelled, "run {run}: {result:?}");
        assert!(took < Duration::from_secs(3), "run {run}: {took:?}");
        assert_clean();
        let runsc = fs::canonicalize(setting("ISOLYN_RUNSC_DIR").join("runsc")).unwrap();
        let survivors: Vec<_> = fs::read_dir("/proc")
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| {
                entry
                    .file_name()
                    .as_encoded_bytes()
                    .iter()
                    .all(u8::is_ascii_digit)
            })
            .filter(|entry| {
                fs::read_link(entry.path().join("exe")).is_ok_and(|exe| {
                    exe == runsc
                        || exe
                            .as_os_str()
                            .as_encoded_bytes()
                            .starts_with(runsc.as_os_str().as_encoded_bytes())
                })
            })
            .map(|entry| entry.file_name())
            .collect();
        assert!(
            survivors.is_empty(),
            "run {run}: runsc processes remain: {survivors:?}"
        );
    }
    let peer = worker
        .execute_checked("echo", b"after".to_vec(), native_limits(), &[], None)
        .unwrap();
    assert_eq!(peer.outcome, Outcome::Succeeded);
    assert_eq!(peer.stdout.bytes, b"after");
    assert_clean();
    eprintln!(
        "cancelled 40 runs as runsc created the cgroup; {unpopulated} before any process joined it; worker still serves"
    );
}

#[cfg(target_os = "linux")]
fn native_probe(worker: &mut GvisorExecutor) {
    let elf = fs::read(setting("ISOLYN_NATIVE_PROBE")).unwrap();
    worker
        .register("probe", &elf, Sha256::digest(&elf).into())
        .unwrap();
}

/// A native guest reports what it can observe from inside the sandbox. It
/// sees only its own process, gVisor's kernel identity, no host path in its
/// mounts, an empty environment and no capabilities. Signalling every other
/// process finds none, tracing its parent fails, and host paths are absent.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_guest_sees_only_its_own_sandbox() {
    let mut worker = native_executor();
    native_probe(&mut worker);
    let result = worker
        .execute_checked("probe", b"p".to_vec(), native_limits(), &[], None)
        .unwrap();
    let report = String::from_utf8_lossy(&result.stdout.bytes).into_owned();
    eprintln!(
        "guest view: {:?} exit {:?}\n{report}",
        result.outcome, result.exit_code
    );
    assert_eq!(result.outcome, Outcome::Succeeded, "{result:?}");
    let values = |key: &str| -> Vec<&str> {
        report
            .lines()
            .filter_map(|line| line.strip_prefix(key)?.strip_prefix(' '))
            .collect()
    };
    let one = |key: &str| {
        let found = values(key);
        assert_eq!(found.len(), 1, "{key}: {found:?}");
        found[0]
    };

    let processes = values("cmdline");
    assert!(!processes.is_empty());
    for process in &processes {
        assert!(process.ends_with(" /workload"), "{process}");
    }
    let host_version = fs::read_to_string("/proc/version").unwrap();
    assert_ne!(one("version"), host_version.trim());
    let stage = setting("ISOLYN_GVISOR_SCRATCH");
    let stage = stage.parent().unwrap().to_str().unwrap();
    for mount in values("mount") {
        for host in [stage, "/home/", "isolyn-"] {
            assert!(!mount.contains(host), "guest mount names {host}: {mount}");
        }
    }
    // runsc may supply defaults such as HOME; no worker credential appears.
    for name in one("environ").split(',').filter(|name| !name.is_empty()) {
        let upper = name.to_ascii_uppercase();
        assert!(
            ![
                "ISOLYN_", "GITHUB_", "ACTIONS_", "RUNNER_", "SUDO_", "SSH_", "AWS_"
            ]
            .iter()
            .any(|prefix| upper.starts_with(prefix))
                && !["TOKEN", "SECRET", "PASSWORD"]
                    .iter()
                    .any(|word| upper.contains(word)),
            "guest environment has {name}"
        );
    }
    let status = values("status");
    assert!(
        status.contains(&"Uid: 65534 65534 65534 65534"),
        "{status:?}"
    );
    assert!(status.contains(&"CapEff: 0000000000000000"), "{status:?}");
    // kill(-1, SIGKILL) fails with ESRCH: there is no other process to signal.
    assert_eq!(one("kill_all"), "-1 3");
    let traced: Vec<&str> = one("ptrace_parent").split(' ').collect();
    assert_eq!(traced[1], "-1", "{traced:?}");
    for path in values("host_path") {
        assert!(!path.ends_with(" visible"), "{path}");
    }

    let again = worker
        .execute_checked("echo", b"after".to_vec(), native_limits(), &[], None)
        .unwrap();
    assert_eq!(again.outcome, Outcome::Succeeded, "{again:?}");
    assert_clean();
}

/// A guest writes 1 MiB chunks into every candidate directory. The root is
/// read-only; memory-backed filesystems are charged to the sandbox's memory
/// limit; and the host's scratch directory, sampled throughout, never grows
/// beyond the bundle itself.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn native_guest_writes_are_bounded_by_memory_not_host_scratch() {
    use std::os::unix::fs::MetadataExt;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn disk_bytes(path: &Path) -> u64 {
        let Ok(meta) = fs::symlink_metadata(path) else {
            return 0; // removed while sampling
        };
        let mut total = meta.blocks() * 512;
        if meta.is_dir()
            && let Ok(entries) = fs::read_dir(path)
        {
            for entry in entries.filter_map(Result::ok) {
                total += disk_bytes(&entry.path());
            }
        }
        total
    }

    let mut worker = native_executor();
    native_probe(&mut worker);
    let limits = Limits {
        memory_bytes: 64 * 1024 * 1024,
        ..native_limits()
    };
    let scratch = setting("ISOLYN_GVISOR_SCRATCH");
    let before = disk_bytes(&scratch);
    let done = AtomicBool::new(false);
    let (result, (peak, samples)) = thread::scope(|scope| {
        let sampler = scope.spawn(|| {
            let (mut peak, mut samples) = (0, 0);
            while !done.load(Ordering::Acquire) {
                peak = disk_bytes(&scratch).max(peak);
                samples += 1;
                thread::sleep(Duration::from_millis(5));
            }
            (peak, samples)
        });
        let result = worker
            .execute_checked("probe", b"f".to_vec(), limits, &[], None)
            .unwrap();
        done.store(true, Ordering::Release);
        (result, sampler.join().unwrap())
    });
    let stdout = String::from_utf8_lossy(&result.stdout.bytes).into_owned();
    eprintln!(
        "guest fill: {:?} exit {:?}\n{stdout}host scratch: {before} bytes before, peak {peak} over {samples} samples",
        result.outcome, result.exit_code
    );
    assert!(
        matches!(
            result.outcome,
            Outcome::Succeeded | Outcome::ResourceExhausted
        ),
        "{result:?}"
    );
    for line in stdout.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        assert_eq!(fields[0], "fill", "{line}");
        let written: usize = fields[2].parse().unwrap();
        assert!(written <= limits.memory_bytes, "{line}");
        assert_ne!(fields[3], "limit", "{line}");
    }
    assert!(samples > 0);
    assert!(
        peak < before + (16 << 20),
        "host scratch reached {peak} bytes"
    );

    let again = worker
        .execute_checked("echo", b"after".to_vec(), native_limits(), &[], None)
        .unwrap();
    assert_eq!(again.outcome, Outcome::Succeeded, "{again:?}");
    assert_clean();
}

/// A second cleanup fault: a child cgroup created inside the active workload
/// cgroup prevents its removal. As with the scratch fault, the failure keeps
/// the original outcome, the worker is retired, and the engine keeps global
/// capacity charged after the operator removes the leftovers.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn managed_native_cgroup_removal_failure_retires_worker_and_retains_global_capacity() {
    use std::num::NonZeroUsize;

    use isolyn::engine::{
        BackendError, CandidateStatus, Engine, EngineError, Policy, Preference, Request, Runtime,
        Variant, Worker,
    };
    use isolyn::gvisor::GvisorError;

    let workers = vec![
        Worker::Gvisor(native_executor()),
        Worker::Gvisor(native_executor()),
    ];
    let limits = native_limits();
    let policy = Policy::new(&[Runtime::Gvisor], &[], limits, true).unwrap();
    let mut engine = Engine::new(policy, workers, NonZeroUsize::MIN, 1);
    engine
        .register_workload(
            "echo",
            &[Variant {
                runtime: Runtime::Gvisor,
                artifact: "echo",
                digest: Sha256::digest(fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap()).into(),
            }],
        )
        .unwrap();
    let request = || Request {
        workload: "echo",
        preference: Preference::Auto,
        input: b"fresh".to_vec(),
        limits,
        requirements: &[],
        cancellation: None,
    };
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let run = scope.spawn(|| {
            engine.execute(Request {
                input: vec![6, b'G'],
                cancellation: Some(&cancel),
                ..request()
            })
        });
        let group = active_group(None);
        let bundle = setting("ISOLYN_GVISOR_SCRATCH").join(group.file_name().unwrap());
        let pin = group.join("verification-pin");
        fs::create_dir(&pin).unwrap();
        let cancelled = Instant::now();
        cancel.cancel();

        let report = run.join().unwrap().unwrap();
        let took = cancelled.elapsed();
        let (original, cause) = match report.execution {
            Err(BackendError::Gvisor(GvisorError::CleanupFailed {
                original, cause, ..
            })) => (original, cause),
            other => panic!(
                "a child cgroup did not make cleanup fail ({other:?}); pin present: {}",
                pin.exists()
            ),
        };
        assert_eq!(original, Outcome::Cancelled);
        assert!(took < Duration::from_secs(20), "{took:?}");
        assert!(pin.exists());
        assert_eq!(
            engine.select(&request()).unwrap().candidates[1].status,
            CandidateStatus::Selected
        );
        assert!(matches!(
            engine.execute(request()),
            Err(EngineError::CapacityQuarantined)
        ));

        fs::remove_dir(&pin).unwrap();
        if group.exists() {
            fs::remove_dir(&group).unwrap();
        }
        if bundle.exists() {
            fs::remove_dir_all(&bundle).unwrap();
        }
        assert_clean();
        assert!(matches!(
            engine.execute(request()),
            Err(EngineError::CapacityQuarantined)
        ));
        eprintln!(
            "native cgroup cleanup fault: {original:?} after {took:?}, {cause}; worker retired with capacity retained after operator cleanup"
        );
    });
}

#[cfg(target_os = "linux")]
struct ScratchPin(PathBuf);

#[cfg(target_os = "linux")]
impl ScratchPin {
    fn mount(path: PathBuf) -> Self {
        assert_ne!(
            fs::read_link("/proc/self/ns/mnt").unwrap(),
            fs::read_link("/proc/1/ns/mnt").unwrap()
        );
        fs::write(&path, b"").unwrap();
        assert!(
            Command::new("/bin/mount")
                .args(["--bind", "/dev/null"])
                .arg(&path)
                .status()
                .unwrap()
                .success()
        );
        Self(path)
    }

    fn remove(mut self) {
        assert!(
            Command::new("/bin/umount")
                .arg(&self.0)
                .status()
                .unwrap()
                .success()
        );
        self.0.clear();
    }
}

#[cfg(target_os = "linux")]
impl Drop for ScratchPin {
    fn drop(&mut self) {
        if !self.0.as_os_str().is_empty() {
            let _ = Command::new("/bin/umount").arg(&self.0).status();
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "requires a dedicated disposable AMD64 Linux worker with pinned runsc"]
fn managed_native_cleanup_failure_retires_worker_and_retains_global_capacity() {
    use std::num::NonZeroUsize;

    use isolyn::engine::{
        BackendError, CandidateStatus, Engine, EngineError, Policy, Preference, Request, Runtime,
        Variant, Worker,
    };
    use isolyn::gvisor::GvisorError;

    let workers = vec![
        Worker::Gvisor(native_executor()),
        Worker::Gvisor(native_executor()),
    ];
    let limits = native_limits();
    let policy = Policy::new(&[Runtime::Gvisor], &[], limits, true).unwrap();
    let mut engine = Engine::new(policy, workers, NonZeroUsize::MIN, 1);
    engine
        .register_workload(
            "echo",
            &[Variant {
                runtime: Runtime::Gvisor,
                artifact: "echo",
                digest: Sha256::digest(fs::read(setting("ISOLYN_NATIVE_FIXTURE")).unwrap()).into(),
            }],
        )
        .unwrap();

    let request = || Request {
        workload: "echo",
        preference: Preference::Auto,
        input: b"fresh".to_vec(),
        limits,
        requirements: &[],
        cancellation: None,
    };
    let cancel = CancellationToken::default();
    thread::scope(|scope| {
        let run = scope.spawn(|| {
            engine.execute(Request {
                input: vec![6, b'Q'],
                cancellation: Some(&cancel),
                ..request()
            })
        });
        let group = active_group(None);
        let bundle = setting("ISOLYN_GVISOR_SCRATCH").join(group.file_name().unwrap());
        let pin = ScratchPin::mount(bundle.join("verification-pin"));
        cancel.cancel();

        let report = run.join().unwrap().unwrap();
        let Err(BackendError::Gvisor(GvisorError::CleanupFailed {
            original, cause, ..
        })) = report.execution
        else {
            panic!("unconfirmed cleanup did not surface as an error")
        };
        assert_eq!(original, Outcome::Cancelled);
        assert!(matches!(
            *cause,
            GvisorError::Runtime("native scratch still contains a mount")
        ));
        assert!(!group.exists());
        assert!(bundle.join("verification-pin").exists());
        assert_eq!(
            engine.select(&request()).unwrap().candidates[1].status,
            CandidateStatus::Selected
        );
        assert!(matches!(
            engine.execute(request()),
            Err(EngineError::CapacityQuarantined)
        ));

        pin.remove();
        fs::remove_dir_all(&bundle).unwrap();
        assert_clean();
        assert!(matches!(
            engine.execute(request()),
            Err(EngineError::CapacityQuarantined)
        ));
        eprintln!(
            "native cleanup fault: {original:?}, {cause}; worker retired with capacity retained after operator cleanup"
        );
    });
}
