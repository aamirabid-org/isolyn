// Native guest probe for the disposable gVisor suite only. It reports what a
// guest can observe and do from inside the sandbox. Built without Cargo as a
// static, non-PIE musl executable:
//   rustc -O --edition 2024 --target x86_64-unknown-linux-musl \
//     -C target-feature=+crt-static -C relocation-model=static native-probe.rs
//
// Input "p": one "key value" line per observation.
// Input "f": writes 1 MiB chunks into every candidate directory until a write
// fails or 512 MiB are written, printing a line per directory.
// Input "n" followed by a port: lists the visible network interfaces and
// tries TCP connections to 127.0.0.1 at that port and to 1.1.1.1:443.

use std::fs;
use std::io::{self, Read, Write};

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn ptrace(request: i64, pid: i32, address: usize, data: usize) -> i64;
    fn getppid() -> i32;
    fn getpid() -> i32;
}

const SIGKILL: i32 = 9;
const PTRACE_ATTACH: i64 = 16;

fn errno() -> i32 {
    io::Error::last_os_error().raw_os_error().unwrap_or(0)
}

fn report(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "self {}", unsafe { getpid() })?;
    let mut pids: Vec<u32> = fs::read_dir("/proc")?
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    pids.sort();
    writeln!(out, "pids {pids:?}")?;
    for pid in &pids {
        let cmdline = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        let cmdline = String::from_utf8_lossy(&cmdline).replace('\0', " ");
        writeln!(out, "cmdline {pid} {}", cmdline.trim())?;
    }
    let version = fs::read_to_string("/proc/version").unwrap_or_default();
    writeln!(out, "version {}", version.trim())?;
    for line in fs::read_to_string("/proc/self/mountinfo")?.lines() {
        writeln!(out, "mount {line}")?;
    }
    let environ = fs::read("/proc/self/environ").unwrap_or_default();
    // Names only; values are never printed.
    let names: Vec<String> = environ
        .split(|&b| b == 0)
        .filter(|entry| !entry.is_empty())
        .map(|entry| String::from_utf8_lossy(entry.split(|&b| b == b'=').next().unwrap_or(b"")).into_owned())
        .collect();
    writeln!(out, "environ {}", names.join(","))?;
    let status = fs::read_to_string("/proc/self/status")?;
    for key in ["Uid:", "Gid:", "CapEff:", "CapBnd:", "NoNewPrivs:", "Seccomp:"] {
        if let Some(line) = status.lines().find(|line| line.starts_with(key)) {
            writeln!(out, "status {}", line.split_whitespace().collect::<Vec<_>>().join(" "))?;
        }
    }
    // Signal every process the guest may signal, other than itself.
    let killed = unsafe { kill(-1, SIGKILL) };
    writeln!(out, "kill_all {killed} {}", if killed == 0 { 0 } else { errno() })?;
    let parent = unsafe { getppid() };
    let traced = unsafe { ptrace(PTRACE_ATTACH, parent, 0, 0) };
    writeln!(out, "ptrace_parent {parent} {traced} {}", if traced == 0 { 0 } else { errno() })?;
    for path in ["/etc/shadow", "/etc/passwd", "/root", "/home", "/var/lib", "/proc/1/root/etc"] {
        let outcome = match fs::metadata(path) {
            Ok(_) => "visible".to_owned(),
            Err(error) => error.raw_os_error().unwrap_or(0).to_string(),
        };
        writeln!(out, "host_path {path} {outcome}")?;
    }
    Ok(())
}

fn fill(out: &mut impl Write) -> io::Result<()> {
    let chunk = vec![0x5a_u8; 1 << 20];
    for dir in ["/", "/tmp", "/dev/shm", "/dev"] {
        let path = format!("{}/isolyn-fill", dir.trim_end_matches('/'));
        let mut written = 0usize;
        let result = fs::File::create(&path).and_then(|mut file| {
            while written < 512 << 20 {
                file.write_all(&chunk)?;
                written += chunk.len();
            }
            Ok(())
        });
        let outcome = match result {
            Ok(()) => "limit".to_owned(),
            Err(error) => error.raw_os_error().unwrap_or(0).to_string(),
        };
        writeln!(out, "fill {dir} {written} {outcome}")?;
        let _ = fs::remove_file(&path);
    }
    Ok(())
}

fn network(out: &mut impl Write) -> io::Result<()> {
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    let mut port = String::new();
    io::stdin().read_to_string(&mut port)?;
    let port: u16 = port.trim().parse().unwrap_or(1);
    match fs::read_to_string("/proc/net/dev") {
        Ok(dev) => {
            let names: Vec<&str> = dev
                .lines()
                .skip(2)
                .filter_map(|line| line.split(':').next())
                .map(str::trim)
                .collect();
            writeln!(out, "interfaces {}", names.join(","))?;
        }
        Err(error) => writeln!(out, "interfaces {}", error.raw_os_error().unwrap_or(0))?,
    }
    for target in [format!("127.0.0.1:{port}"), "1.1.1.1:443".to_owned()] {
        let address: SocketAddr = target.parse().unwrap();
        let outcome = match TcpStream::connect_timeout(&address, Duration::from_millis(500)) {
            Ok(_) => "connected".to_owned(),
            Err(error) => format!("{:?}", error.kind()),
        };
        writeln!(out, "connect {target} {outcome}")?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let mut mode = [0u8; 1];
    io::stdin().read_exact(&mut mode)?;
    let mut out = io::stdout().lock();
    match &mode {
        b"p" => report(&mut out),
        b"f" => fill(&mut out),
        b"n" => network(&mut out),
        _ => Err(io::Error::other("unknown mode")),
    }
}
