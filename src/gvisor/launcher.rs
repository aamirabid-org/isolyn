mod checks;
mod diagnostics;
mod process;

use std::fs;
use std::io::{self, PipeReader, PipeWriter};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::backend::{Invocation, RunError, RunResult, RuntimeBackend};
use crate::{
    ArtifactKind, BackendCapabilities, CancellationToken, CapturedStream, Outcome, Registration,
};

use super::{GvisorError, PROFILE, artifact};

pub(super) struct Launcher {
    runsc: PathBuf,
    scratch: PathBuf,
    cgroup_parent: PathBuf,
    quarantined: bool,
}

impl Launcher {
    pub(super) fn open(
        release_dir: &Path,
        scratch: &Path,
        cgroup_parent: &Path,
    ) -> Result<Self, GvisorError> {
        if !cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            return Err(GvisorError::UnsupportedHost);
        }
        // SAFETY: geteuid takes no arguments and just reads process credentials.
        if unsafe { libc::geteuid() } != 0 {
            return Err(GvisorError::Configuration(
                "native execution requires an operator-managed root worker",
            ));
        }
        checks::release(release_dir)?;
        checks::trusted_dir(scratch)?;
        if fs::metadata(scratch)?.mode() & 0o077 != 0 {
            return Err(GvisorError::Configuration(
                "native scratch directory must be private to the worker",
            ));
        }
        checks::cgroup_parent(cgroup_parent)?;
        Ok(Self {
            runsc: release_dir.join("runsc"),
            scratch: scratch.to_owned(),
            cgroup_parent: cgroup_parent.to_owned(),
            quarantined: false,
        })
    }

    pub(super) fn is_quarantined(&self) -> bool {
        self.quarantined
    }

    fn command(&self, bundle: &Path, action: &str) -> Command {
        let mut command = Command::new(&self.runsc);
        command
            .current_dir(bundle)
            .env_clear()
            .env("GOMAXPROCS", "2")
            .arg("--root")
            .arg(bundle.join("state"))
            .args([
                "--platform=systrap",
                "--network=none",
                "--gofer-network-namespace=new",
                "--host-uds=none",
                "--host-fifo=none",
                "--directfs=false",
                "--overlay2=none",
                "--sandbox-creation-cpu-policy=1x",
                "--sandbox-lifecycle-cpu-policy=1x",
                "--host-settings=check",
                "--sidecar-release-enforcement-policy=ALWAYS",
                "--log=/dev/null",
            ])
            .arg(action);
        command
    }

    fn run(
        &self,
        bundle: &Path,
        id: &str,
        cgroup: &Path,
        memory: usize,
        streams: &mut GuestIo<'_>,
        monitor: &Monitor<'_>,
    ) -> Result<i32, Abort> {
        // Keep the Sentry alive independently of the guest. An independent
        // runsc wait cannot recover the status of an exited detached Sentry.
        process::create_sandbox(
            self.command(bundle, "create")
                .arg("--no-root-container")
                .arg("--bundle")
                .arg(bundle)
                .arg(id),
            monitor,
        )?;
        let state = process::control(
            self.command(bundle, "state").arg(id),
            "state",
            monitor,
            || Ok(()),
        )?;
        let state: Value = json_response(&state)?;
        let pid = state["pid"]
            .as_u64()
            .filter(|pid| *pid > 0)
            .ok_or(GvisorError::Runtime("runsc state omitted the Sentry PID"))?;
        if state["id"].as_str() != Some(id) || state["status"].as_str() != Some("created") {
            return Err(GvisorError::Runtime("unexpected runsc create state").into());
        }
        checks::controls(cgroup, memory)?;
        checks::verify_sentry(cgroup, pid)?;

        process::control(
            self.command(bundle, "start").arg(id),
            "start sandbox",
            monitor,
            || Ok(()),
        )?;
        let guest_bundle = bundle.join("guest");
        let guest_id = guest_id(id);
        process::control(
            self.command(bundle, "create")
                .arg("--bundle")
                .arg(&guest_bundle)
                .arg(&guest_id),
            "create workload",
            monitor,
            || Ok(()),
        )?;
        checks::controls(cgroup, memory)?;
        checks::verify_sentry(cgroup, pid)?;

        monitor.check()?;
        let mut command = self.command(bundle, "start");
        command.arg(&guest_id);
        streams.attach(&mut command)?;
        let mut child = command.spawn()?;
        // Command retains its copies of the guest pipe ends.
        drop(command);
        match process::wait(&mut child, monitor, || streams.pump(true)) {
            Ok(status) if status.success() => {}
            Ok(status) => {
                streams.pump(false)?;
                return Err(
                    process::command_error("start workload", status, &streams.err.bytes).into(),
                );
            }
            Err(error) => return Err(process::finish_aborted(&mut child, error)),
        }
        let report = process::control(
            self.command(bundle, "wait").arg(&guest_id),
            "wait",
            monitor,
            || streams.pump(true),
        )?;
        let report: Value = json_response(&report)?;
        if report["id"].as_str() != Some(&guest_id) {
            return Err(
                GvisorError::Runtime("runsc wait returned a different container ID").into(),
            );
        }
        let exit = report["exitStatus"]
            .as_u64()
            .filter(|status| *status < 256)
            .ok_or(GvisorError::Runtime(
                "runsc wait omitted a valid exit status",
            ))?;
        Ok(exit as i32)
    }

    fn cleanup(
        &self,
        bundle: &Path,
        id: &str,
        cgroup: &Path,
        streams: &mut GuestIo<'_>,
    ) -> Result<(), Abort> {
        streams.stdin = None;
        let monitor = Monitor {
            deadline: Instant::now() + Duration::from_secs(5),
            cancellation: None,
        };
        // Even if signalling fails, ask the pinned runtime to clean up, then
        // require independent evidence of both runtime deletion and removal.
        diagnostics::snapshot("before cgroup kill", bundle, cgroup);
        let kill = checks::kill(cgroup, Instant::now() + Duration::from_secs(2));
        diagnostics::snapshot("after cgroup kill, before runtime delete", bundle, cgroup);
        let guest_delete = process::control(
            self.command(bundle, "delete")
                .args(["--force", &guest_id(id)]),
            "delete workload",
            &monitor,
            || streams.pump(false),
        );
        let sandbox_delete = process::control(
            self.command(bundle, "delete").args(["--force", id]),
            "delete sandbox",
            &monitor,
            || streams.pump(false),
        );
        diagnostics::snapshot("after runtime delete", bundle, cgroup);
        guest_delete?;
        sandbox_delete?;
        // runsc creates the workload cgroup early in `create`. A cancellation
        // that stops `create` before runsc records the sandbox leaves that
        // cgroup unknown to `delete`. Isolyn owns the path, so it removes the
        // group itself, but only once it is unpopulated: the kernel refuses to
        // remove a group that still holds processes or child groups.
        if cgroup.try_exists()? && checks::empty(cgroup)? {
            checks::remove_empty_group(cgroup)?;
        }
        if cgroup.try_exists()? {
            return Err(
                GvisorError::Runtime("native workload cgroup remained after delete").into(),
            );
        }
        let state = process::control(
            self.command(bundle, "list").arg("--quiet"),
            "list",
            &monitor,
            || streams.pump(false),
        )?;
        if !state.is_empty() {
            return Err(GvisorError::Runtime("runsc retained native runtime state").into());
        }
        kill?;
        while streams.stdout.is_some() || streams.stderr.is_some() {
            monitor.check()?;
            streams.pump(false)?;
            std::thread::sleep(Duration::from_millis(2));
        }
        Ok(())
    }
}

impl RuntimeBackend for Launcher {
    type Prepared = Vec<u8>;
    type PrepareError = GvisorError;
    type StartError = GvisorError;
    type Diagnostic = GvisorError;

    fn capabilities(&self) -> &BackendCapabilities {
        &PROFILE
    }

    fn prepare(
        &self,
        kind: ArtifactKind,
        bytes: &[u8],
    ) -> Result<(Vec<u8>, Registration), GvisorError> {
        if kind != ArtifactKind::LinuxStaticElf {
            return Err(GvisorError::InvalidArtifact(
                "gVisor profile expects a static Linux ELF",
            ));
        }
        artifact::validate(bytes)?;
        Ok((
            bytes.to_vec(),
            Registration {
                compilation: Duration::ZERO,
            },
        ))
    }

    fn execute(
        &mut self,
        elf: &Vec<u8>,
        invocation: Invocation<'_>,
    ) -> Result<RunResult<GvisorError>, RunError<GvisorError>> {
        if self.quarantined {
            return Err(RunError::Start(GvisorError::Quarantined));
        }
        let monitor = Monitor {
            deadline: invocation.deadline,
            cancellation: invocation.cancellation,
        };
        let mut streams = GuestIo::new(&invocation.input, invocation.limits.output_bytes);
        if let Err(Abort::Interrupted(outcome)) = monitor.check() {
            return Ok(streams.result(outcome, None, None));
        }

        let bundle = tempfile::Builder::new()
            .prefix("isolyn-")
            .tempdir_in(&self.scratch)
            .map_err(|e| RunError::Start(e.into()))?;
        let id = bundle
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or(RunError::Start(GvisorError::Configuration(
                "invalid runtime ID",
            )))?;
        let cgroup = self.cgroup_parent.join(id);
        if cgroup.try_exists().map_err(|e| RunError::Start(e.into()))? {
            return Err(RunError::Start(GvisorError::Configuration(
                "native cgroup ID is already in use",
            )));
        }
        let memory = invocation.limits.memory_bytes;
        if let Err(error) = materialize(&bundle, id, elf, &cgroup, memory) {
            if let Err(cleanup) = bundle.close() {
                self.quarantined = true;
                return Err(cleanup_failed(
                    Outcome::InfrastructureError,
                    cleanup.into(),
                    Some(error),
                ));
            }
            return Err(RunError::Start(error));
        }

        let mut run = self.run(bundle.path(), id, &cgroup, memory, &mut streams, &monitor);
        let unreaped = matches!(run, Err(Abort::Unreaped(_)));
        if !unreaped && let Err(interrupted) = monitor.check() {
            run = Err(interrupted);
        }
        let oom = if cgroup.try_exists().unwrap_or(true) {
            checks::oom_kills(&cgroup)
        } else {
            Ok(0)
        };
        let (outcome, code, diagnostic) = match (run, oom) {
            (Err(Abort::Interrupted(outcome)), _) => (outcome, None, None),
            (Err(Abort::Unreaped(original)), _) => (original, None, None),
            (_, Ok(kills)) if kills != 0 => (Outcome::ResourceExhausted, None, None),
            (Err(Abort::Failure(error)), _) | (_, Err(error)) => {
                (Outcome::InfrastructureError, None, Some(error))
            }
            (Ok(0), _) => (Outcome::Succeeded, Some(0), None),
            (Ok(code), _) => (Outcome::GuestFailed, Some(code), None),
        };

        let cleanup = self.cleanup(bundle.path(), id, &cgroup, &mut streams);
        let cleanup = cleanup.and_then(|()| {
            if unreaped {
                Err(GvisorError::Runtime("runsc execution command could not be reaped").into())
            } else {
                Ok(())
            }
        });
        if let Err(error) = cleanup {
            self.quarantined = true;
            let _retained = bundle.keep();
            let cause = match error {
                Abort::Failure(error) => error,
                Abort::Interrupted(_) => GvisorError::Runtime("native cleanup deadline exceeded"),
                Abort::Unreaped(_) => {
                    GvisorError::Runtime("runsc cleanup command could not be reaped")
                }
            };
            return Err(cleanup_failed(outcome, cause, diagnostic));
        }
        diagnostics::snapshot("before scratch removal", bundle.path(), &cgroup);
        if let Err(error) = checks::ensure_unmounted(bundle.path()) {
            self.quarantined = true;
            let _retained = bundle.keep();
            return Err(cleanup_failed(outcome, error, diagnostic));
        }
        let bundle_path = bundle.path().to_owned();
        if let Err(error) = bundle.close() {
            diagnostics::snapshot("scratch removal failed", &bundle_path, &cgroup);
            self.quarantined = true;
            return Err(cleanup_failed(outcome, error.into(), diagnostic));
        }
        Ok(streams.result(outcome, code, diagnostic))
    }
}

fn cleanup_failed(
    original: Outcome,
    cause: GvisorError,
    execution_error: Option<GvisorError>,
) -> RunError<GvisorError> {
    RunError::CleanupFailed {
        original,
        cause: GvisorError::CleanupFailed {
            original,
            cause: Box::new(cause),
            execution_error: execution_error.map(Box::new),
        },
    }
}

fn guest_id(sandbox_id: &str) -> String {
    format!("{sandbox_id}-workload")
}

fn materialize(
    bundle: &TempDir,
    id: &str,
    elf: &[u8],
    cgroup: &Path,
    memory: usize,
) -> Result<(), GvisorError> {
    use std::os::unix::fs::PermissionsExt;

    let group = cgroup
        .strip_prefix("/sys/fs/cgroup")
        .map_err(|_| GvisorError::Configuration("invalid workload cgroup"))?;
    let relative = Path::new("/").join(group);
    let path = relative
        .to_str()
        .ok_or(GvisorError::Configuration("cgroup path must be UTF-8"))?;
    let sandbox = sandbox_config(path, memory);
    fs::write(bundle.path().join("config.json"), sandbox.to_string())?;

    let guest = bundle.path().join("guest");
    fs::create_dir(&guest)?;
    let rootfs = guest.join("rootfs");
    fs::create_dir(&rootfs)?;
    fs::set_permissions(&rootfs, fs::Permissions::from_mode(0o755))?;
    let entry = rootfs.join("workload");
    fs::write(&entry, elf)?;
    fs::set_permissions(&entry, fs::Permissions::from_mode(0o555))?;
    let config = workload_config(id);
    fs::write(guest.join("config.json"), config.to_string())?;
    Ok(())
}

fn workload_config(sandbox_id: &str) -> Value {
    json!({
        "ociVersion": "1.1.0",
        "root": {"path": "rootfs", "readonly": true},
        "process": {
            "terminal": false, "args": ["/workload"], "cwd": "/", "env": [],
            "user": {"uid": 65534, "gid": 65534}, "noNewPrivileges": true,
            "capabilities": {"bounding": [], "effective": [], "inheritable": [], "permitted": [], "ambient": []}
        },
        "mounts": [],
        "linux": {
            "namespaces": [{"type":"pid"},{"type":"mount"},{"type":"ipc"},{"type":"uts"},{"type":"network"}]
        },
        "annotations": {
            "io.kubernetes.cri.container-type": "container",
            "io.kubernetes.cri.sandbox-id": sandbox_id
        }
    })
}

fn sandbox_config(cgroup: &str, memory: usize) -> Value {
    json!({
        "ociVersion": "1.1.0",
        "mounts": [],
        "linux": {
            "cgroupsPath": cgroup,
            "namespaces": [{"type":"pid"},{"type":"mount"},{"type":"ipc"},{"type":"uts"},{"type":"network"}],
            "resources": {
                "memory": {"limit": memory, "swap": memory},
                "cpu": {"quota": checks::CPU_QUOTA, "period": checks::CPU_PERIOD},
                "pids": {"limit": checks::PIDS}
            }
        }
    })
}

fn json_response(bytes: &[u8]) -> Result<Value, GvisorError> {
    serde_json::from_slice(bytes).map_err(|_| GvisorError::Runtime("invalid runsc JSON response"))
}

struct Monitor<'a> {
    deadline: Instant,
    cancellation: Option<&'a CancellationToken>,
}

impl Monitor<'_> {
    fn check(&self) -> Result<(), Abort> {
        if Instant::now() >= self.deadline {
            return Err(Abort::Interrupted(Outcome::TimedOut));
        }
        if self
            .cancellation
            .is_some_and(CancellationToken::is_cancelled)
        {
            return Err(Abort::Interrupted(Outcome::Cancelled));
        }
        Ok(())
    }
}

enum Abort {
    Interrupted(Outcome),
    Failure(GvisorError),
    Unreaped(Outcome),
}

impl Abort {
    fn outcome(&self) -> Outcome {
        match self {
            Self::Interrupted(outcome) | Self::Unreaped(outcome) => *outcome,
            Self::Failure(_) => Outcome::InfrastructureError,
        }
    }
}

impl From<io::Error> for Abort {
    fn from(e: io::Error) -> Self {
        Self::Failure(e.into())
    }
}
impl From<GvisorError> for Abort {
    fn from(e: GvisorError) -> Self {
        Self::Failure(e)
    }
}

struct GuestIo<'a> {
    input: &'a [u8],
    remaining: usize,
    stdin: Option<PipeWriter>,
    stdout: Option<PipeReader>,
    stderr: Option<PipeReader>,
    out: CapturedStream,
    err: CapturedStream,
}

impl<'a> GuestIo<'a> {
    fn new(input: &'a [u8], remaining: usize) -> Self {
        Self {
            input,
            remaining,
            stdin: None,
            stdout: None,
            stderr: None,
            out: CapturedStream::default(),
            err: CapturedStream::default(),
        }
    }

    fn attach(&mut self, command: &mut Command) -> io::Result<()> {
        let (guest_in, stdin) = io::pipe()?;
        let (stdout, guest_out) = io::pipe()?;
        let (stderr, guest_err) = io::pipe()?;
        process::nonblocking(&stdin)?;
        process::nonblocking(&stdout)?;
        process::nonblocking(&stderr)?;
        command
            .stdin(Stdio::from(guest_in))
            .stdout(Stdio::from(guest_out))
            .stderr(Stdio::from(guest_err));
        self.stdin = Some(stdin);
        self.stdout = Some(stdout);
        self.stderr = Some(stderr);
        Ok(())
    }

    fn pump(&mut self, feed_input: bool) -> Result<(), Abort> {
        self.out.truncated |=
            process::drain(&mut self.stdout, &mut self.out.bytes, &mut self.remaining)?;
        self.err.truncated |=
            process::drain(&mut self.stderr, &mut self.err.bytes, &mut self.remaining)?;
        if feed_input {
            process::feed(&mut self.stdin, &mut self.input)?;
        }
        Ok(())
    }

    fn result(
        self,
        outcome: Outcome,
        exit_code: Option<i32>,
        infrastructure_error: Option<GvisorError>,
    ) -> RunResult<GvisorError> {
        RunResult {
            outcome,
            exit_code,
            stdout: self.out,
            stderr: self.err,
            infrastructure_error,
        }
    }
}

#[cfg(test)]
mod tests;
