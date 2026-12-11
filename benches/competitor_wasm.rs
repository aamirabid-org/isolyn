//! Isolyn side of the M5 in-process comparison with Extism
//! (docs/records/m5/M5_C1_COMPETITORS.md). Same CSV layout as the Extism harness.
//!
//!   cargo bench --bench competitor_wasm -- WASM_DIR INPUTS_DIR SAMPLES ROUND OUT_CSV CHECKS_TXT
//!
//! WASM_DIR holds the example workloads built for wasm32-wasip1. Every
//! Isolyn call instantiates a fresh module instance (path `fresh`).
use std::fmt::Write as _;
use std::fs;
use std::io::{BufWriter, Write};
use std::time::{Duration, Instant};

use isolyn::wasmtime::WasmtimeExecutor;
use isolyn::{Limits, Outcome, sha256};
use sha2::Digest;

const WORKLOADS: [(&str, &str); 4] = [
    ("echo", "echo"),
    ("csv-to-json", "csv_to_json"),
    ("primes", "primes"),
    ("order-router", "order_router"),
];
const LIMITS: Limits = Limits {
    timeout: Duration::from_secs(2),
    memory_bytes: 64 * 1024 * 1024,
    output_bytes: 64 * 1024,
};
const WARMUP: usize = 20;
const SPIN: &str = r#"(module (memory (export "memory") 1) (func (export "_start") (loop br 0)))"#;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn main() {
    // cargo bench appends --bench; keep positional arguments only.
    let args: Vec<String> = std::env::args().filter(|a| !a.starts_with("--")).collect();
    let [_, wasm_dir, inputs, samples, round, out, checks] = args.as_slice() else {
        eprintln!("usage: competitor_wasm WASM_DIR INPUTS_DIR SAMPLES ROUND OUT_CSV CHECKS_TXT");
        std::process::exit(2);
    };
    let samples: usize = samples.parse().unwrap();
    let mut csv = BufWriter::new(fs::File::create(out).unwrap());
    writeln!(
        csv,
        "system,path,workload,round,trial,phase_ns,total_ns,status,output_bytes,output_sha256"
    )
    .unwrap();

    let started = Instant::now();
    let mut executor = WasmtimeExecutor::new().unwrap();
    let setup_ns = started.elapsed().as_nanos();
    writeln!(
        csv,
        "isolyn,setup_engine,-,{round},0,{setup_ns},{setup_ns},ok,0,-"
    )
    .unwrap();
    for (workload, file) in WORKLOADS {
        let wasm = fs::read(format!("{wasm_dir}/{file}.wasm")).unwrap();
        let started = Instant::now();
        let registration = executor.register(workload, &wasm, sha256(&wasm)).unwrap();
        writeln!(
            csv,
            "isolyn,setup_register,{workload},{round},0,{},{},ok,0,-",
            registration.compilation.as_nanos(),
            started.elapsed().as_nanos()
        )
        .unwrap();
    }

    for (workload, _) in WORKLOADS {
        let input = fs::read(format!("{inputs}/{workload}.input")).unwrap();
        for trial in 0..WARMUP + samples {
            let started = Instant::now();
            let execution = executor.execute(workload, input.clone(), LIMITS).unwrap();
            let total = started.elapsed();
            if trial < WARMUP {
                continue;
            }
            let status = if execution.outcome == Outcome::Succeeded {
                "ok"
            } else {
                "error"
            };
            let output = &execution.stdout.bytes;
            writeln!(
                csv,
                "isolyn,fresh,{workload},{round},{},{},{},{status},{},{}",
                trial - WARMUP + 1,
                execution.elapsed.as_nanos(),
                total.as_nanos(),
                output.len(),
                hex(&sha2::Sha256::digest(output))
            )
            .unwrap();
        }
    }
    csv.flush().unwrap();

    let mut report = String::new();
    let started = Instant::now();
    let run = executor
        .execute("primes", b"200000000".to_vec(), LIMITS)
        .unwrap();
    let _ = writeln!(
        report,
        "memory: primes 200000000 (200 MB sieve) with a 64 MiB limit -> {:?} after {:?}",
        run.outcome,
        started.elapsed()
    );
    let spin = wat::parse_str(SPIN).unwrap();
    executor.register("spin", &spin, sha256(&spin)).unwrap();
    let started = Instant::now();
    let run = executor
        .execute(
            "spin",
            Vec::new(),
            Limits {
                timeout: Duration::from_millis(50),
                ..LIMITS
            },
        )
        .unwrap();
    let _ = writeln!(
        report,
        "deadline: spin with a 50 ms timeout -> {:?} after {:?}",
        run.outcome,
        started.elapsed()
    );
    let run = executor
        .execute("echo", vec![b'x'; 1 << 20], LIMITS)
        .unwrap();
    let _ = writeln!(
        report,
        "output: echo of 1 MiB -> {:?}, {} bytes kept, truncated {}",
        run.outcome,
        run.stdout.bytes.len(),
        run.stdout.truncated
    );
    let _ = writeln!(
        report,
        "network and host files: the WASI profile links no sockets and preopens no directories (verified by the M3/M4 denial tests)"
    );
    fs::write(checks, report).unwrap();
}
