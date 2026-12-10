use std::fs;
use std::path::Path;

pub(super) fn snapshot(phase: &str, bundle: &Path, group: &Path) {
    if std::env::var_os("ISOLYN_NATIVE_DIAGNOSTICS").as_deref() != Some("1".as_ref()) {
        return;
    }
    eprintln!("native lifecycle {phase}: bundle={bundle:?} cgroup={group:?}");
    for name in [
        "cgroup.events",
        "cgroup.procs",
        "memory.events",
        "cpu.max",
        "pids.current",
    ] {
        eprintln!(
            "  {name}: {:?}",
            fs::read_to_string(group.join(name)).map(|text| text.trim().to_owned())
        );
    }
    let worker_ns = fs::read_link("/proc/self/ns/mnt").ok();
    eprintln!("  worker mount namespace: {worker_ns:?}");
    mounts(Path::new("/proc/self"), bundle, true);

    let Ok(processes) = fs::read_dir("/proc") else {
        return;
    };
    let parent = group
        .parent()
        .and_then(|path| path.strip_prefix("/sys/fs/cgroup").ok())
        .map(|path| Path::new("/").join(path));
    for process in processes
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .as_encoded_bytes()
                .iter()
                .all(u8::is_ascii_digit)
        })
        .take(4096)
    {
        let proc = process.path();
        let Ok(membership) = fs::read_to_string(proc.join("cgroup")) else {
            continue;
        };
        let comm = fs::read_to_string(proc.join("comm")).unwrap_or_default();
        let in_worker = membership
            .lines()
            .filter_map(|line| line.strip_prefix("0::"))
            .any(|path| {
                parent
                    .as_ref()
                    .is_some_and(|parent| Path::new(path).starts_with(parent))
            });
        if !in_worker && !comm.starts_with("runsc") && !comm.starts_with("gvisor") {
            continue;
        }
        let namespace = fs::read_link(proc.join("ns/mnt")).ok();
        let cwd = fs::read_link(proc.join("cwd")).ok();
        let root = fs::read_link(proc.join("root")).ok();
        let state = fs::read_to_string(proc.join("status"))
            .ok()
            .and_then(|text| {
                text.lines().find_map(|line| {
                    line.strip_prefix("State:")
                        .map(str::trim)
                        .map(str::to_owned)
                })
            });
        eprintln!(
            "  pid={:?} comm={:?} state={state:?} cgroup={:?} mount_ns={namespace:?} cwd={cwd:?} root={root:?}",
            process.file_name(),
            comm.trim(),
            membership.trim()
        );
        if namespace.is_some() && namespace != worker_ns {
            mounts(&proc, bundle, false);
        }
    }
}

fn mounts(proc: &Path, bundle: &Path, worker: bool) {
    let Ok(info) = fs::read_to_string(proc.join("mountinfo")) else {
        return;
    };
    let bundle = bundle.to_string_lossy();
    for line in info
        .lines()
        .filter(|line| {
            let target = line.split_whitespace().nth(4).unwrap_or_default();
            line.contains(bundle.as_ref())
                || if worker {
                    matches!(target, "/" | "/run")
                } else {
                    matches!(target, "/" | "/root" | "/proc")
                }
        })
        .take(32)
    {
        eprintln!("  {proc:?} mountinfo {line:?}");
    }
}
