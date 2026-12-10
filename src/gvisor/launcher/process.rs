use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{Abort, Monitor};

const POLL: Duration = Duration::from_millis(2);

pub(super) fn nonblocking(stream: &impl AsRawFd) -> io::Result<()> {
    let fd = stream.as_raw_fd();
    // SAFETY: The caller owns a live descriptor. fcntl does not retain it.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(super) fn drain(
    stream: &mut Option<impl Read>,
    target: &mut Vec<u8>,
    remaining: &mut usize,
) -> io::Result<bool> {
    let mut buffer = [0; 4096];
    let mut discarded = false;
    for _ in 0..16 {
        let Some(reader) = stream else { break };
        match reader.read(&mut buffer) {
            Ok(0) => {
                *stream = None;
                break;
            }
            Ok(len) => {
                let keep = len.min(*remaining);
                target.extend_from_slice(&buffer[..keep]);
                *remaining -= keep;
                discarded |= keep != len;
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                break;
            }
            Err(e) => return Err(e),
        }
    }
    Ok(discarded)
}

pub(super) fn feed(stream: &mut Option<impl Write>, input: &mut &[u8]) -> io::Result<()> {
    if input.is_empty() {
        *stream = None;
    }
    if let Some(writer) = stream {
        match writer.write(&input[..input.len().min(8192)]) {
            Ok(len) => *input = &input[len..],
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => *stream = None,
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(e),
        }
    }
    if input.is_empty() {
        *stream = None;
    }
    Ok(())
}

pub(super) fn wait(
    child: &mut Child,
    monitor: &Monitor<'_>,
    mut pump: impl FnMut() -> Result<(), Abort>,
) -> Result<ExitStatus, Abort> {
    loop {
        monitor.check()?;
        pump()?;
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        thread::sleep(POLL.min(monitor.deadline.saturating_duration_since(Instant::now())));
    }
}

fn reap(child: &mut Child) -> io::Result<()> {
    if child.try_wait()?.is_some() {
        return Ok(());
    }
    let kill = child.kill();
    let until = Instant::now() + Duration::from_secs(1);
    loop {
        if child.try_wait()?.is_some() {
            return Ok(());
        }
        kill.as_ref().map_err(|e| io::Error::from(e.kind()))?;
        if Instant::now() >= until {
            return Err(io::Error::other(
                "runsc control process could not be reaped",
            ));
        }
        thread::sleep(POLL);
    }
}

pub(super) fn control(
    command: &mut Command,
    action: &'static str,
    monitor: &Monitor<'_>,
    pump: impl FnMut() -> Result<(), Abort>,
) -> Result<Vec<u8>, Abort> {
    run_control(command, action, monitor, pump, true)
}

pub(super) fn create_sandbox(command: &mut Command, monitor: &Monitor<'_>) -> Result<(), Abort> {
    // runsc donates copies of stdio to the process-free Sentry. The direct
    // create child has exited when its diagnostics are read, but the Sentry
    // retains those copies until teardown. There is no response to parse.
    run_control(command, "create sandbox", monitor, || Ok(()), false).map(|_| ())
}

fn run_control(
    command: &mut Command,
    action: &'static str,
    monitor: &Monitor<'_>,
    mut pump: impl FnMut() -> Result<(), Abort>,
    require_closed_pipes: bool,
) -> Result<Vec<u8>, Abort> {
    monitor.check()?;
    let mut child = command
        .stdin(Stdio::null())
        .stderr(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let result: Result<Vec<u8>, Abort> = (|| {
        let mut stdout = child.stdout.take();
        let mut stderr = child.stderr.take();
        let mut errors = Vec::new();
        let mut error_budget = 4096;
        let mut data = Vec::new();
        let mut budget = 16 * 1024;
        if let Some(stream) = &stdout {
            nonblocking(stream)?;
        }
        if let Some(stream) = &stderr {
            nonblocking(stream)?;
        }
        let mut pump = || {
            drain(&mut stderr, &mut errors, &mut error_budget)?;
            if drain(&mut stdout, &mut data, &mut budget)? {
                return Err(super::GvisorError::Runtime(
                    "runsc control response exceeded its limit",
                )
                .into());
            }
            pump()
        };
        let status = wait(&mut child, monitor, &mut pump)?;
        pump()?;
        if require_closed_pipes && (stdout.is_some() || stderr.is_some()) {
            return Err(super::GvisorError::Runtime("runsc control pipe did not close").into());
        }
        if !status.success() {
            return Err(command_error(action, status, &errors).into());
        }
        Ok(data)
    })();
    if let Err(error) = &result
        && reap(&mut child).is_err()
    {
        return Err(Abort::Unreaped(error.outcome()));
    }
    result
}

pub(super) fn finish_aborted(child: &mut Child, original: Abort) -> Abort {
    if reap(child).is_err() {
        Abort::Unreaped(original.outcome())
    } else {
        original
    }
}

pub(super) fn command_error(
    action: &'static str,
    status: ExitStatus,
    stderr: &[u8],
) -> super::GvisorError {
    super::GvisorError::RuntimeCommand {
        action,
        status,
        stderr: String::from_utf8_lossy(&stderr[..stderr.len().min(4096)]).into_owned(),
    }
}
