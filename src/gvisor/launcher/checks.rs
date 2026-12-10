use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use super::GvisorError;

const FILES: &[(&str, &str)] = &[
    (
        "runsc",
        "15b0e3718438e51222fc20522b6e24c4a22c1cefaaadd33da6fc7499fd63baad",
    ),
    (
        "gvisor-bin/checkpointgofer",
        "22fe398cab88fc213ebb61845579ee91958bef6ae938e267ef02914e484a4e63",
    ),
    (
        "gvisor-bin/runsc-metric-server",
        "fac6848694507692070fd56601cee87b3d916e249a8b49631d2d89dd7411066c",
    ),
    (
        "gvisor-bin/runsc-netgofer",
        "04dc3e7908eeb48cb93661310c1670103243633772d196ea80295678d08e923e",
    ),
    (
        "gvisor-bin/runsc-fd-parking",
        "03af90d07ea466c10ecc3e3ba839b2a59540959dd3286aea3886917cba850c11",
    ),
    (
        "gvisor-bin/gvisor-sentry-prewarmer",
        "f042cd65806680fd109d18d588c52a97c4f56eb4270d3b2033dce74e6049e672",
    ),
    (
        "gvisor-bin/gvisor-proc-umounter",
        "b3bbbaef5ddc62084e5febd19d3acca14f3d42b2a25d8552fb40def699467019",
    ),
    (
        "gvisor-bin/gvisor_sentry",
        "b106b06acd5bc3e0a0e50e16b9ad032fe894af73be7e612d401a5046dc5066bb",
    ),
];

pub(super) const PIDS: u64 = 128;
pub(super) const CPU_QUOTA: u64 = 100_000;
pub(super) const CPU_PERIOD: u64 = 100_000;

pub(super) fn trusted_dir(path: &Path) -> Result<(), GvisorError> {
    if !path.is_absolute() || fs::canonicalize(path)? != path {
        return Err(GvisorError::Configuration(
            "operator directories must be absolute and free of symlinks",
        ));
    }
    for ancestor in path.ancestors() {
        let meta = fs::symlink_metadata(ancestor)?;
        if !meta.is_dir() || meta.uid() != 0 || meta.mode() & 0o022 != 0 {
            return Err(GvisorError::Configuration(
                "operator directories must be root-owned and protected from writes",
            ));
        }
    }
    Ok(())
}

pub(super) fn release(dir: &Path) -> Result<(), GvisorError> {
    trusted_dir(dir)?;
    let companions = dir.join("gvisor-bin");
    trusted_dir(&companions)?;
    if fs::read_dir(&companions)?.count() != FILES.len() - 1 {
        return Err(GvisorError::IntegrityMismatch);
    }
    for &(name, expected) in FILES {
        let path = dir.join(name);
        let meta = fs::symlink_metadata(&path)?;
        if !meta.is_file()
            || meta.uid() != 0
            || meta.mode() & 0o6022 != 0
            || meta.mode() & 0o111 == 0
        {
            return Err(GvisorError::IntegrityMismatch);
        }
        let mut hasher = Sha256::new();
        let read = io::copy(
            &mut File::open(path)?.take(128 * 1024 * 1024 + 1),
            &mut hasher,
        )?;
        if read > 128 * 1024 * 1024 || format!("{:x}", hasher.finalize()) != expected {
            return Err(GvisorError::IntegrityMismatch);
        }
    }
    Ok(())
}

pub(super) fn cgroup_parent(path: &Path) -> Result<(), GvisorError> {
    trusted_dir(path)?;
    let Ok(relative) = path.strip_prefix("/sys/fs/cgroup") else {
        return Err(GvisorError::Configuration(
            "expected a dedicated cgroup below /sys/fs/cgroup",
        ));
    };
    if relative.as_os_str().is_empty() {
        return Err(GvisorError::Configuration(
            "the root cgroup cannot be used for native jobs",
        ));
    }

    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        let path = std::ffi::CString::new(path.as_os_str().as_bytes())
            .map_err(|_| GvisorError::Configuration("invalid cgroup path"))?;
        let mut stat = std::mem::MaybeUninit::<libc::statfs>::uninit();
        // SAFETY: The path is NUL-terminated and the output pointer is writable.
        if unsafe { libc::statfs(path.as_ptr(), stat.as_mut_ptr()) } != 0 {
            return Err(io::Error::last_os_error().into());
        }
        // SAFETY: statfs succeeded and initialized the structure.
        if unsafe { stat.assume_init() }.f_type != libc::CGROUP2_SUPER_MAGIC {
            return Err(GvisorError::Configuration(
                "the configured cgroup must be on cgroup v2",
            ));
        }
    }
    let enabled = fs::read_to_string(path.join("cgroup.subtree_control"))?;
    if !["cpu", "memory", "pids"]
        .iter()
        .all(|required| enabled.split_whitespace().any(|active| &active == required))
    {
        return Err(GvisorError::Configuration(
            "cpu, memory and pids must be delegated to native job cgroups",
        ));
    }
    OpenOptions::new()
        .write(true)
        .open(path.join("cgroup.kill"))?;
    Ok(())
}

pub(super) fn controls(group: &Path, memory: usize) -> Result<(), GvisorError> {
    for (name, expected) in [
        ("memory.max", memory.to_string()),
        ("memory.swap.max", "0".into()),
        ("cpu.max", format!("{CPU_QUOTA} {CPU_PERIOD}")),
        ("pids.max", PIDS.to_string()),
    ] {
        if fs::read_to_string(group.join(name))?.trim() != expected {
            return Err(GvisorError::Runtime(
                "runtime cgroup controls did not match the requested profile",
            ));
        }
    }
    OpenOptions::new()
        .write(true)
        .open(group.join("cgroup.kill"))?;
    Ok(())
}

pub(super) fn verify_sentry(group: &Path, pid: u64) -> Result<(), GvisorError> {
    let relative = group
        .strip_prefix("/sys/fs/cgroup")
        .map_err(|_| GvisorError::Runtime("invalid workload cgroup"))?;
    let expected = Path::new("/").join(relative);
    let status = fs::read_to_string(format!("/proc/{pid}/cgroup"))?;
    if pid == 0
        || !status.lines().any(|line| {
            line.strip_prefix("0::")
                .is_some_and(|path| Path::new(path).starts_with(&expected))
        })
    {
        return Err(GvisorError::Runtime(
            "gVisor Sentry is outside the workload cgroup",
        ));
    }
    Ok(())
}

pub(super) fn oom_kills(group: &Path) -> Result<u64, GvisorError> {
    let events = fs::read_to_string(group.join("memory.events"))?;
    event(&events, "oom_kill").ok_or(GvisorError::Runtime("missing cgroup OOM counter"))
}

fn event(contents: &str, key: &str) -> Option<u64> {
    contents.lines().find_map(|line| {
        let (name, value) = line.split_once(' ')?;
        (name == key).then(|| value.parse().ok()).flatten()
    })
}

pub(super) fn empty(group: &Path) -> Result<bool, GvisorError> {
    match fs::read_to_string(group.join("cgroup.events")) {
        Ok(events) => event(&events, "populated")
            .map(|n| n == 0)
            .ok_or(GvisorError::Runtime("missing cgroup population state")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(!group.try_exists()?),
        Err(e) => Err(e.into()),
    }
}

pub(super) fn kill(group: &Path, until: Instant) -> Result<(), GvisorError> {
    if empty(group)? {
        return Ok(());
    }
    match OpenOptions::new()
        .write(true)
        .open(group.join("cgroup.kill"))
    {
        Ok(mut file) => file.write_all(b"1")?,
        Err(e) if e.kind() == io::ErrorKind::NotFound && empty(group)? => return Ok(()),
        Err(e) => return Err(e.into()),
    }
    while !empty(group)? {
        if Instant::now() >= until {
            return Err(GvisorError::Runtime(
                "native workload cgroup remained populated",
            ));
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    Ok(())
}

pub(super) fn ensure_unmounted(bundle: &Path) -> Result<(), GvisorError> {
    if !cfg!(target_os = "linux") {
        return Err(GvisorError::UnsupportedHost);
    }
    let mountinfo = fs::read("/proc/thread-self/mountinfo")?;
    if has_mount(&mountinfo, bundle) {
        return Err(GvisorError::Runtime(
            "native scratch still contains a mount",
        ));
    }
    Ok(())
}

pub(super) fn has_mount(mountinfo: &[u8], bundle: &Path) -> bool {
    let mut escaped = Vec::new();
    for &byte in bundle.as_os_str().as_encoded_bytes() {
        match byte {
            b' ' => escaped.extend_from_slice(br"\040"),
            b'\t' => escaped.extend_from_slice(br"\011"),
            b'\n' => escaped.extend_from_slice(br"\012"),
            b'\\' => escaped.extend_from_slice(br"\134"),
            byte => escaped.push(byte),
        }
    }
    mountinfo
        .split(|byte| *byte == b'\n')
        .filter_map(|line| line.split(|byte| *byte == b' ').nth(4))
        .any(|target| {
            target
                .strip_prefix(escaped.as_slice())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(b"/"))
        })
}
