//! Extism side of the M5 in-process comparison (docs/records/m5/M5_C1_COMPETITORS.md).
//!
//!   extism-host PLUGIN INPUTS_DIR SAMPLES ROUND OUT_CSV CHECKS_TXT
//!
//! Paths: `fresh` instantiates a new plugin from a compiled module for every
//! call, as Isolyn does; `reuse` keeps one plugin instance across calls,
//! Extism's common use, which is not isolation-equivalent because guest
//! memory persists between calls.
use std::fmt::Write as _;
use std::fs;
use std::io::{BufWriter, Write};
use std::time::{Duration, Instant};

use extism::{CompiledPlugin, Manifest, Plugin, PluginBuilder, Wasm};
use sha2::{Digest, Sha256};

const WORKLOADS: [(&str, &str); 4] = [
    ("echo", "echo"),
    ("csv-to-json", "csv_to_json"),
    ("primes", "primes"),
    ("order-router", "order_router"),
];
const MEMORY_PAGES: u32 = 1024; // 64 MiB
const TIMEOUT: Duration = Duration::from_secs(2);
const WARMUP: usize = 20;

fn builder(wasm: &[u8], timeout: Duration) -> PluginBuilder<'static> {
    let manifest = Manifest::new([Wasm::data(wasm.to_vec())])
        .with_timeout(timeout)
        .with_memory_max(MEMORY_PAGES);
    PluginBuilder::new(manifest).with_wasi(false)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut s, b| {
        let _ = write!(s, "{b:02x}");
        s
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, plugin, inputs, samples, round, out, checks] = args.as_slice() else {
        eprintln!("usage: extism-host PLUGIN INPUTS_DIR SAMPLES ROUND OUT_CSV CHECKS_TXT");
        std::process::exit(2);
    };
    let samples: usize = samples.parse().unwrap();
    let wasm = fs::read(plugin).unwrap();
    let mut csv = BufWriter::new(fs::File::create(out).unwrap());
    writeln!(
        csv,
        "system,path,workload,round,trial,phase_ns,total_ns,status,output_bytes,output_sha256"
    )
    .unwrap();

    let started = Instant::now();
    let compiled = CompiledPlugin::new(builder(&wasm, TIMEOUT)).unwrap();
    let compile_ns = started.elapsed().as_nanos();
    let started = Instant::now();
    let mut reused = Plugin::new_from_compiled(&compiled).unwrap();
    let instantiate_ns = started.elapsed().as_nanos();
    writeln!(
        csv,
        "extism,setup_compile,-,{round},0,{compile_ns},{compile_ns},ok,0,-"
    )
    .unwrap();
    writeln!(
        csv,
        "extism,setup_instantiate,-,{round},0,{instantiate_ns},{instantiate_ns},ok,0,-"
    )
    .unwrap();

    for (workload, export) in WORKLOADS {
        let input = fs::read(format!("{inputs}/{workload}.input")).unwrap();
        for trial in 0..WARMUP + samples {
            // Alternate which path goes first in each trial.
            let order = if trial % 2 == 0 {
                ["fresh", "reuse"]
            } else {
                ["reuse", "fresh"]
            };
            for path in order {
                let started = Instant::now();
                let (phase, result) = if path == "fresh" {
                    let mut plugin = Plugin::new_from_compiled(&compiled).unwrap();
                    let instantiated = started.elapsed();
                    let result = plugin.call::<&[u8], Vec<u8>>(export, &input);
                    (instantiated, result)
                } else {
                    let result = reused.call::<&[u8], Vec<u8>>(export, &input);
                    (Duration::ZERO, result)
                };
                let total = started.elapsed();
                if trial < WARMUP {
                    continue;
                }
                let (status, output) = match result {
                    Ok(output) => ("ok", output),
                    Err(_) => ("error", Vec::new()),
                };
                writeln!(
                    csv,
                    "extism,{path},{workload},{round},{},{},{},{status},{},{}",
                    trial - WARMUP + 1,
                    phase.as_nanos(),
                    total.as_nanos(),
                    output.len(),
                    hex(&Sha256::digest(&output))
                )
                .unwrap();
            }
        }
    }
    csv.flush().unwrap();

    // Enforcement, observed rather than configured.
    let mut report = String::new();
    let mut plugin = Plugin::new_from_compiled(&compiled).unwrap();
    let started = Instant::now();
    let result = plugin.call::<&[u8], Vec<u8>>("primes", b"200000000");
    let _ = writeln!(
        report,
        "memory: primes 200000000 (200 MB sieve) with a 64 MiB maximum -> {} after {:?}",
        match &result {
            Ok(output) => format!("succeeded with {:?}", String::from_utf8_lossy(output)),
            Err(error) => format!("error: {error}"),
        },
        started.elapsed()
    );
    let short = CompiledPlugin::new(builder(&wasm, Duration::from_millis(50))).unwrap();
    let mut plugin = Plugin::new_from_compiled(&short).unwrap();
    let started = Instant::now();
    let result = plugin.call::<&[u8], Vec<u8>>("spin", b"");
    let _ = writeln!(
        report,
        "deadline: spin with a 50 ms timeout -> {} after {:?}",
        match &result {
            Ok(_) => "returned".to_owned(),
            Err(error) => format!("error: {error}"),
        },
        started.elapsed()
    );
    let mut plugin = Plugin::new_from_compiled(&compiled).unwrap();
    let result = plugin.call::<&[u8], Vec<u8>>("network", b"");
    let _ = writeln!(
        report,
        "network: HTTP request with no allowed hosts -> {}",
        match &result {
            Ok(output) => format!("succeeded: {:?}", String::from_utf8_lossy(output)),
            Err(error) => format!(
                "error: {}",
                error
                    .chain()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" | ")
                    .replace('\n', " ")
            ),
        }
    );
    let mut plugin = Plugin::new_from_compiled(&compiled).unwrap();
    let big = vec![b'x'; 1 << 20];
    let result = plugin.call::<&[u8], Vec<u8>>("echo", &big);
    let _ = writeln!(
        report,
        "output: echo of 1 MiB -> {}",
        match &result {
            Ok(output) => format!("{} bytes returned (no output limit)", output.len()),
            Err(error) => format!("error: {error}"),
        }
    );
    let _ = writeln!(
        report,
        "host files: plugin built without WASI (with_wasi(false)); no filesystem imports exist"
    );
    fs::write(checks, report).unwrap();
}
