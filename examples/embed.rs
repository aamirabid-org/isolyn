//! Embed the managed engine: register operator-built artifacts, run them from
//! several threads, cancel one in flight, and see policy reject a request.
//!
//! Build the example workloads first, then pass their directory:
//!   (cd examples/workloads && cargo build --release --target wasm32-wasip1)
//!   cargo run --release --example embed -- examples/workloads/target/wasm32-wasip1/release
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use isolyn::engine::{Engine, EngineError, Policy, Preference, Request, Runtime, Variant, Worker};
use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{Access, CancellationToken, Limits, Outcome, Requirement};

const WORKLOADS: [(&str, &str); 3] = [
    ("csv-to-json", "csv_to_json.wasm"),
    ("primes", "primes.wasm"),
    ("order-router", "order_router.wasm"),
];

fn request<'a>(
    workload: &'a str,
    input: &[u8],
    cancellation: Option<&'a CancellationToken>,
) -> Request<'a> {
    Request {
        workload,
        preference: Preference::Auto,
        input: input.to_vec(),
        limits: Limits {
            timeout: Duration::from_secs(2),
            memory_bytes: 64 << 20,
            output_bytes: 64 << 10,
        },
        requirements: &[],
        cancellation,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(std::env::args().nth(1).ok_or("usage: embed ARTIFACT_DIR")?);

    // In production the expected digests come from your release records, not
    // from hashing the file you are about to trust.
    let mut artifacts = Vec::new();
    for (name, file) in WORKLOADS {
        let wasm = std::fs::read(dir.join(file))?;
        let digest = isolyn::sha256(&wasm);
        artifacts.push((name, wasm, digest));
    }

    // Two workers, each holding its own prepared copy of every artifact.
    let mut workers = Vec::new();
    for _ in 0..2 {
        let mut executor = WasmtimeExecutor::new()?;
        for (name, wasm, digest) in &artifacts {
            executor.register(name, wasm, *digest)?;
        }
        workers.push(Worker::Wasmtime(executor));
    }
    let ceilings = Limits {
        timeout: Duration::from_secs(3),
        memory_bytes: 64 << 20,
        output_bytes: 64 << 10,
    };
    let policy = Policy::new(
        &[Runtime::Wasmtime],
        &[Requirement::Network(Access::Denied)],
        ceilings,
        false,
    )?;
    let mut engine = Engine::new(policy, workers, NonZeroUsize::new(2).unwrap(), 2);
    for (name, _, digest) in &artifacts {
        let variant = Variant {
            runtime: Runtime::Wasmtime,
            artifact: name,
            digest: *digest,
        };
        engine.register_workload(name, &[variant])?;
    }
    let engine = Arc::new(engine);

    // Two requests in parallel from separate threads.
    let handles: Vec<_> = [("csv-to-json", &b"a,b\n1,x\n"[..]), ("primes", b"1000000")]
        .into_iter()
        .map(|(workload, input)| {
            let engine = engine.clone();
            thread::spawn(move || (workload, engine.execute(request(workload, input, None))))
        })
        .collect();
    for handle in handles {
        let (workload, report) = handle.join().unwrap();
        let execution = report?.execution?;
        let stdout = String::from_utf8_lossy(&execution.stdout().bytes);
        println!("{workload}: {:?} {}", execution.outcome(), stdout.trim());
        assert_eq!(execution.outcome(), Outcome::Succeeded);
    }

    // Cancel a long computation from another thread.
    let token = CancellationToken::default();
    let canceller = {
        let token = token.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(50));
            token.cancel();
        })
    };
    let report = engine.execute(request("primes", b"60000000", Some(&token)))?;
    canceller.join().unwrap();
    let execution = report.execution?;
    println!(
        "cancelled run: {:?} after {:?}",
        execution.outcome(),
        execution.elapsed()
    );
    assert_eq!(execution.outcome(), Outcome::Cancelled);

    // Policy is enforced before anything runs.
    let forbidden = Request {
        preference: Preference::Explicit(Runtime::Gvisor),
        ..request("primes", b"10", None)
    };
    match engine.execute(forbidden) {
        Err(EngineError::NoEligibleRuntime(decision)) => {
            println!("rejected: {:?}", decision.candidates);
        }
        other => return Err(format!("expected a policy rejection, got {other:?}").into()),
    }
    let capacity = engine.capacity();
    println!("capacity after: {capacity:?}");
    assert_eq!((capacity.in_flight, capacity.quarantined), (0, 0));
    Ok(())
}
