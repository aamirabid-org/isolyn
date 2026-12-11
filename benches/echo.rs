#[path = "../src/deadline.rs"]
mod deadline;
#[path = "../src/output.rs"]
mod output;
#[path = "../src/profile.rs"]
mod profile;

use std::io::{self, Write};
use std::num::NonZeroUsize;
use std::process::Command;
use std::sync::Barrier;
use std::thread;
use std::time::{Duration, Instant};

use isolyn::engine::{
    CompletedExecution, Engine as ManagedEngine, Policy, Preference, Request, Runtime, Variant,
    Worker,
};
use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{CancellationToken, CapturedStream, Limits, Outcome, Sha256Digest};
use sha2::{Digest, Sha256};
use wasmtime::{Engine, InstancePre, Module};

const INPUT: [u8; 256] = [b'x'; 256];
const WARMUP: usize = 30;
const WARM_SAMPLES: usize = 300;
const COLD_SAMPLES: usize = 30;
const WORKERS: usize = 4;
const RUNS_PER_WORKER: usize = 100;
const BATCHES: usize = 9;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Isolyn,
    Wasmtime,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Isolyn => "isolyn",
            Self::Wasmtime => "wasmtime",
        }
    }
}

enum Runner {
    Isolyn(WasmtimeExecutor),
    Wasmtime(Engine, InstancePre<profile::State>),
}

impl Runner {
    fn new(kind: Kind, wasm: &[u8], digest: Sha256Digest) -> (Self, Duration, Duration, Duration) {
        let start = Instant::now();
        match kind {
            Kind::Isolyn => {
                let mut runner = WasmtimeExecutor::new().unwrap();
                let setup = start.elapsed();
                let start = Instant::now();
                let registration = runner.register("echo", wasm, digest).unwrap();
                (
                    Self::Isolyn(runner),
                    setup,
                    start.elapsed(),
                    registration.compilation,
                )
            }
            Kind::Wasmtime => {
                let engine = profile::engine().unwrap();
                let linker = profile::linker(&engine).unwrap();
                let setup = start.elapsed();
                let start = Instant::now();
                let module = Module::from_binary(&engine, wasm).unwrap();
                let compilation = start.elapsed();
                let instance = profile::prelink(&linker, &module).unwrap();
                (
                    Self::Wasmtime(engine, instance),
                    setup,
                    start.elapsed(),
                    compilation,
                )
            }
        }
    }

    fn execute(&mut self) -> Duration {
        let input = INPUT.to_vec();
        let limits = Limits::default();
        let start = Instant::now();
        let (stdout, stderr) = match self {
            Self::Isolyn(runner) => {
                let run = runner.execute("echo", input, limits).unwrap();
                assert_eq!(run.outcome, Outcome::Succeeded);
                (run.stdout, run.stderr)
            }
            Self::Wasmtime(engine, prelinked) => {
                let deadline = start + limits.timeout;
                let output = output::Output::new(limits.output_bytes);
                let mut store =
                    profile::store(engine, input, &output, limits.memory_bytes, deadline, None);
                let worker = deadline::DeadlineWorker::start(engine, deadline, None).unwrap();
                let instance = prelinked.instantiate(&mut store).unwrap();
                instance
                    .get_typed_func::<(), ()>(&mut store, "_start")
                    .unwrap()
                    .call(&mut store, ())
                    .unwrap();
                assert!(!store.data().denied);
                assert!(Instant::now() < deadline);
                worker.finish().unwrap();
                drop(store);
                let mut output = output.lock().unwrap();
                (
                    std::mem::take(&mut output.stdout),
                    std::mem::take(&mut output.stderr),
                )
            }
        };
        let elapsed = start.elapsed();
        assert_eq!(stdout.bytes, INPUT);
        assert!(!stdout.truncated);
        assert!(stderr.bytes.is_empty());
        assert!(!stderr.truncated);
        elapsed
    }
}

fn sample(
    out: &mut impl Write,
    kind: Kind,
    mode: &str,
    phase: &str,
    index: usize,
    time: Duration,
    runs: usize,
) -> io::Result<()> {
    writeln!(
        out,
        "{},{mode},{phase},{index},{},{runs}",
        kind.name(),
        time.as_nanos()
    )
}

fn main() -> io::Result<()> {
    let wasm = wat::parse_str(include_str!("../tests/fixtures/echo.wat")).unwrap();
    let digest = Sha256::digest(&wasm).into();
    let mut out = io::stdout().lock();
    let mut args = std::env::args().skip(1);
    let command = args.next();
    if command.as_deref() == Some("--managed") {
        return measure_managed(&mut out, &wasm, digest);
    }
    if command.as_deref() == Some("--cold-child") {
        let kind = match args.next().as_deref() {
            Some("isolyn") => Kind::Isolyn,
            Some("wasmtime") => Kind::Wasmtime,
            _ => unreachable!("unknown benchmark path"),
        };
        let index = args.next().unwrap().parse().unwrap();
        let start = Instant::now();
        let (mut runner, setup, registration, compilation) = Runner::new(kind, &wasm, digest);
        let execution = runner.execute();
        let first_run = start.elapsed();
        for (phase, time) in [
            ("setup", setup),
            ("registration", registration),
            ("compilation", compilation),
            ("registration_other", registration - compilation),
            ("execution", execution),
            ("first_run", first_run),
        ] {
            sample(&mut out, kind, "cold", phase, index, time, 1)?;
        }
        return Ok(());
    }

    writeln!(
        out,
        "implementation,mode,phase,sample,elapsed_ns,executions"
    )?;
    let paths = [Kind::Isolyn, Kind::Wasmtime];
    let binary = std::env::current_exe()?;
    for index in 1..=COLD_SAMPLES {
        for kind in [paths[index % 2], paths[(index + 1) % 2]] {
            let child = Command::new(&binary)
                .args(["--cold-child", kind.name(), &index.to_string()])
                .output()?;
            assert!(
                child.status.success(),
                "{}",
                String::from_utf8_lossy(&child.stderr)
            );
            out.write_all(&child.stdout)?;
        }
    }

    let mut runners = paths.map(|kind| Runner::new(kind, &wasm, digest).0);
    for index in 0..(WARMUP + WARM_SAMPLES) {
        for side in [index % 2, (index + 1) % 2] {
            let time = runners[side].execute();
            if index >= WARMUP {
                sample(
                    &mut out,
                    paths[side],
                    "warm",
                    "execution",
                    index - WARMUP + 1,
                    time,
                    1,
                )?;
            }
        }
    }

    for index in 1..=BATCHES {
        for kind in [paths[index % 2], paths[(index + 1) % 2]] {
            let time = throughput(kind, &wasm, digest);
            sample(
                &mut out,
                kind,
                "concurrent",
                "batch",
                index,
                time,
                WORKERS * RUNS_PER_WORKER,
            )?;
        }
    }
    Ok(())
}

fn measure_managed(out: &mut impl Write, wasm: &[u8], digest: Sha256Digest) -> io::Result<()> {
    let limits = Limits::default();
    let prepare = || {
        let mut worker = WasmtimeExecutor::new().unwrap();
        worker.register("echo", wasm, digest).unwrap();
        worker
    };
    let mut checked = prepare();
    let policy = Policy::new(&[Runtime::Wasmtime], &[], limits, false).unwrap();
    let mut managed = ManagedEngine::new(
        policy,
        vec![Worker::Wasmtime(prepare())],
        NonZeroUsize::MIN,
        0,
    );
    managed
        .register_workload(
            "echo",
            &[Variant {
                runtime: Runtime::Wasmtime,
                artifact: "echo",
                digest,
            }],
        )
        .unwrap();
    writeln!(out, "path,trial,elapsed_ns")?;
    for trial in 0..(WARMUP + WARM_SAMPLES) {
        for use_managed in [trial % 2 == 0, trial % 2 != 0] {
            let input = INPUT.to_vec();
            let start = Instant::now();
            let (path, run) = if use_managed {
                let report = managed
                    .execute(Request {
                        workload: "echo",
                        preference: Preference::Auto,
                        input,
                        limits,
                        requirements: &[],
                        cancellation: None,
                    })
                    .unwrap();
                let run = match report.execution.unwrap() {
                    CompletedExecution::Wasmtime(run) => run,
                    #[cfg(unix)]
                    CompletedExecution::Gvisor(_) => panic!("unexpected runtime"),
                };
                ("managed", run)
            } else {
                (
                    "checked",
                    checked
                        .execute_checked("echo", input, limits, &[], None)
                        .unwrap(),
                )
            };
            let elapsed = start.elapsed().as_nanos();
            assert_eq!(run.outcome, Outcome::Succeeded);
            assert_eq!(run.exit_code, Some(0));
            assert_eq!(run.stdout.bytes, INPUT);
            assert!(!run.stdout.truncated);
            assert!(run.stderr.bytes.is_empty());
            assert!(!run.stderr.truncated);
            if trial >= WARMUP {
                writeln!(out, "{path},{},{elapsed}", trial - WARMUP + 1)?;
            }
        }
    }
    Ok(())
}

fn throughput(kind: Kind, wasm: &[u8], digest: Sha256Digest) -> Duration {
    let ready = Barrier::new(WORKERS + 1);
    let start = Barrier::new(WORKERS + 1);
    thread::scope(|scope| {
        for _ in 0..WORKERS {
            let mut runner = Runner::new(kind, wasm, digest).0;
            let (ready, start) = (&ready, &start);
            scope.spawn(move || {
                for _ in 0..WARMUP {
                    runner.execute();
                }
                ready.wait();
                start.wait();
                for _ in 0..RUNS_PER_WORKER {
                    runner.execute();
                }
            });
        }
        ready.wait();
        let started = Instant::now();
        start.wait();
        started
    })
    .elapsed()
}
