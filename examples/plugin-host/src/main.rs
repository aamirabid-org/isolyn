//! Example E2: a Rust application that runs operator-approved plugins through
//! the Isolyn library.
//!
//! The application loads plugins named in an operator manifest
//! (`plugins.sha256`, in `sha256sum` format), registers each one under the
//! digest the manifest records, and calls them with untrusted documents on
//! stdin. Every step prints what happened and checks it; the process exits 1
//! if any check fails.
//!
//!   cargo run --release -- PLUGIN_DIR
use std::fmt::Write as _;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use isolyn::engine::{
    Engine, EngineError, Policy, Preference, Report, Request, Runtime, Variant, Worker,
};
use isolyn::wasmtime::{WasmtimeError, WasmtimeExecutor};
use isolyn::{
    Access, CancellationToken, IsolationBoundary, Limits, Outcome, Requirement, Sha256Digest,
};

/// Calls that may run at once. The application never queues plugin calls:
/// a call that finds every slot busy is refused and the caller decides.
const WORKERS: usize = 2;

/// The guarantees every plugin call relies on.
const REQUIREMENTS: [Requirement; 2] = [
    Requirement::Network(Access::Denied),
    Requirement::HostFilesystem(Access::Denied),
];

struct Approved {
    name: String,
    file: PathBuf,
    digest: Sha256Digest,
}

/// Reads `<64 hex digits>  <file>` lines. The plugin name is the file stem.
fn read_manifest(dir: &Path) -> Result<Vec<Approved>, String> {
    let path = dir.join("plugins.sha256");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut approved = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let parse = || -> Option<Approved> {
            let (hex, file) = line.split_once("  ")?;
            let file = file.trim_start_matches('*');
            let name = Path::new(file).file_stem()?.to_str()?.to_owned();
            if hex.len() != 64 || file.contains('/') {
                return None;
            }
            let mut digest = [0u8; 32];
            for (byte, pair) in digest.iter_mut().zip(hex.as_bytes().chunks(2)) {
                *byte = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
            }
            Some(Approved {
                name,
                file: dir.join(file),
                digest,
            })
        };
        approved.push(parse().ok_or(format!(
            "{}:{}: malformed line",
            path.display(),
            number + 1
        ))?);
    }
    Ok(approved)
}

struct Checks {
    failed: usize,
}

impl Checks {
    fn expect(&mut self, ok: bool, what: &str) {
        if !ok {
            self.failed += 1;
            println!("    CHECK FAILED: {what}");
        }
    }
}

fn limits(timeout_ms: u64, memory_mib: usize, output_bytes: usize) -> Limits {
    Limits {
        timeout: Duration::from_millis(timeout_ms),
        memory_bytes: memory_mib << 20,
        output_bytes,
    }
}

fn call(
    engine: &Engine,
    plugin: &str,
    input: &[u8],
    limits: Limits,
    cancellation: Option<&CancellationToken>,
) -> Result<Report, EngineError> {
    engine.execute(Request {
        workload: plugin,
        preference: Preference::Auto,
        input: input.to_vec(),
        limits,
        requirements: &REQUIREMENTS,
        cancellation,
    })
}

/// One line per completed call: outcome, time, and the start of stdout.
fn describe(report: &Report) -> String {
    let mut line = format!("{:?}", report.outcome());
    if let Ok(execution) = &report.execution {
        let stdout = &execution.stdout();
        let text = String::from_utf8_lossy(&stdout.bytes);
        let _ = write!(
            line,
            " after {:.0?}, {} bytes of stdout",
            execution.elapsed(),
            stdout.bytes.len()
        );
        if stdout.truncated {
            line.push_str(" (truncated)");
        }
        if !text.is_empty() && text.len() <= 200 {
            let _ = write!(line, ": {}", text.trim_end().replace('\n', " | "));
        }
    } else if let Err(error) = &report.execution {
        let _ = write!(line, ": {error}");
    }
    line
}

fn stdout_of(report: &Report) -> String {
    report
        .execution
        .as_ref()
        .map(|e| String::from_utf8_lossy(&e.stdout().bytes).into_owned())
        .unwrap_or_default()
}

fn main() -> ExitCode {
    let Some(dir) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("usage: isolyn-example-plugin-host PLUGIN_DIR");
        return ExitCode::from(2);
    };
    match run(&dir) {
        Ok(0) => {
            println!("\nall checks passed");
            ExitCode::SUCCESS
        }
        Ok(failed) => {
            println!("\n{failed} checks failed");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(dir: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let mut checks = Checks { failed: 0 };

    println!("1. Load the plugins the operator approved");
    let approved = read_manifest(dir)?;
    let mut workers = Vec::new();
    for _ in 0..WORKERS {
        let mut executor = WasmtimeExecutor::new()?;
        for plugin in &approved {
            let wasm = std::fs::read(&plugin.file)?;
            // The digest comes from the manifest, never from the file itself.
            let registration = executor.register(&plugin.name, &wasm, plugin.digest)?;
            if workers.is_empty() {
                println!(
                    "   {} ({} bytes, sha256 {}..) compiled in {:.0?}",
                    plugin.name,
                    wasm.len(),
                    plugin.digest[..4]
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>(),
                    registration.compilation
                );
            }
        }
        workers.push(Worker::Wasmtime(executor));
    }

    println!("2. Refuse a plugin file that does not match its approval");
    let redact = approved
        .iter()
        .find(|p| p.name == "redact")
        .ok_or("redact is not approved")?;
    let mut tampered = std::fs::read(&redact.file)?;
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    let mut scratch = WasmtimeExecutor::new()?;
    let refused = scratch.register("redact", &tampered, redact.digest);
    println!(
        "   redact.wasm with one byte changed: {}",
        match &refused {
            Ok(_) => "registered".to_owned(),
            Err(error) => format!("refused ({error})"),
        }
    );
    checks.expect(
        matches!(refused, Err(WasmtimeError::DigestMismatch)),
        "the tampered plugin is refused",
    );

    let ceilings = limits(3000, 64, 64 << 10);
    let policy = Policy::new(&[Runtime::Wasmtime], &REQUIREMENTS, ceilings, false)?;
    let max_in_flight = NonZeroUsize::new(WORKERS).expect("non-zero");
    let mut engine = Engine::new(policy, workers, max_in_flight, 0);
    for plugin in &approved {
        let variant = Variant {
            runtime: Runtime::Wasmtime,
            artifact: &plugin.name,
            digest: plugin.digest,
        };
        engine.register_workload(&plugin.name, &[variant])?;
    }
    let engine = Arc::new(engine);
    let normal = limits(1000, 16, 16 << 10);

    println!("3. Run two plugins on untrusted documents in parallel");
    let document = b"Contact ana@example.com or call 4111-1111-1111-1111 before Friday.\n";
    let handles: Vec<_> = ["word_count", "redact"]
        .into_iter()
        .map(|plugin| {
            let engine = engine.clone();
            thread::spawn(move || (plugin, call(&engine, plugin, document, normal, None)))
        })
        .collect();
    for handle in handles {
        let (plugin, report) = handle.join().expect("plugin thread");
        let report = report?;
        println!("   {plugin}: {}", describe(&report));
        checks.expect(report.outcome() == Outcome::Succeeded, "plugin succeeded");
        let expected = match plugin {
            "word_count" => "{\"lines\":1,\"words\":7,\"chars\":67}\n",
            _ => "Contact [redacted] or call [redacted] before Friday.\n",
        };
        checks.expect(
            stdout_of(&report) == expected,
            &format!("{plugin} output is {expected:?}"),
        );
    }

    println!("4. Each call gets a fresh instance with no host environment or files");
    let host_variables = std::env::vars().count();
    for attempt in 1..=2 {
        let report = call(&engine, "misbehave", b"state", normal, None)?;
        println!("   call {attempt}: {}", describe(&report));
        let out = stdout_of(&report);
        checks.expect(
            out.contains("calls seen by this instance: 1\n"),
            "static state starts fresh",
        );
        checks.expect(
            out.contains("environment variables: 0\n"),
            "no environment variables",
        );
        checks.expect(!out.contains("/etc/passwd: read"), "no host files");
    }
    println!("   (this host process has {host_variables} environment variables)");

    println!("5. Per-call limits stop a misbehaving plugin");
    let report = call(
        &engine,
        "misbehave",
        b"alloc",
        limits(1000, 16, 16 << 10),
        None,
    )?;
    println!("   alloc with 16 MiB of memory: {}", describe(&report));
    checks.expect(
        report.outcome() == Outcome::ResourceExhausted,
        "memory limit reached",
    );
    let report = call(
        &engine,
        "misbehave",
        b"spin",
        limits(300, 16, 16 << 10),
        None,
    )?;
    println!("   spin with a 300 ms deadline: {}", describe(&report));
    checks.expect(report.outcome() == Outcome::TimedOut, "deadline reached");
    let report = call(&engine, "misbehave", b"flood", limits(1000, 16, 4096), None)?;
    println!("   flood with 4 KiB of output: {}", describe(&report));
    let execution = report.execution.as_ref().map_err(|e| e.to_string())?;
    checks.expect(
        execution.stdout().truncated && execution.stdout().bytes.len() == 4096,
        "output kept to 4096 bytes and marked truncated",
    );

    println!("6. The application cancels a call it no longer needs");
    let token = CancellationToken::default();
    let canceller = {
        let token = token.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            token.cancel();
        })
    };
    let report = call(
        &engine,
        "misbehave",
        b"spin",
        limits(3000, 16, 16 << 10),
        Some(&token),
    )?;
    canceller.join().expect("canceller thread");
    println!("   spin, cancelled after 100 ms: {}", describe(&report));
    checks.expect(report.outcome() == Outcome::Cancelled, "call cancelled");

    println!("7. At most {WORKERS} calls run at once; the next one is refused, not queued");
    let busy: Vec<_> = (0..WORKERS)
        .map(|_| {
            let engine = engine.clone();
            thread::spawn(move || {
                call(
                    &engine,
                    "misbehave",
                    b"spin",
                    limits(1000, 16, 16 << 10),
                    None,
                )
            })
        })
        .collect();
    let waited = Instant::now();
    while engine.capacity().in_flight < WORKERS && waited.elapsed() < Duration::from_secs(5) {
        thread::sleep(Duration::from_millis(5));
    }
    let extra = call(&engine, "word_count", b"one more", normal, None);
    println!("   capacity while busy: {:?}", engine.capacity());
    println!(
        "   another call: {}",
        match &extra {
            Ok(report) => describe(report),
            Err(error) => format!("refused ({error})"),
        }
    );
    checks.expect(
        matches!(extra, Err(EngineError::QueueFull)),
        "the extra call is refused with QueueFull",
    );
    for handle in busy {
        let report = handle.join().expect("busy thread")?;
        checks.expect(
            report.outcome() == Outcome::TimedOut,
            "busy call ended at its deadline",
        );
    }

    println!(
        "8. A call that needs a guarantee this host does not provide is refused before it runs"
    );
    let refused = engine.execute(Request {
        workload: "word_count",
        preference: Preference::Auto,
        input: b"text".to_vec(),
        limits: normal,
        requirements: &[Requirement::Isolation(IsolationBoundary::GvisorSandbox)],
        cancellation: None,
    });
    match &refused {
        Err(EngineError::NoEligibleRuntime(decision)) => {
            println!("   refused: {:?}", decision.candidates)
        }
        other => println!("   unexpected: {other:?}"),
    }
    checks.expect(
        matches!(refused, Err(EngineError::NoEligibleRuntime(_))),
        "no eligible runtime",
    );

    let capacity = engine.capacity();
    println!("9. Capacity afterwards: {capacity:?}");
    checks.expect(
        (capacity.in_flight, capacity.queued, capacity.quarantined) == (0, 0, 0),
        "capacity released",
    );
    Ok(checks.failed)
}
