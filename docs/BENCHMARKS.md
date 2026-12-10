# Benchmark plan

Compare direct Wasmtime with the library and HTTP path using the same module, limits and compilation/cache settings. Compare direct runsc and a relevant sandbox service using the same OCI image and isolation configuration. Do not present WASM versus VM latency as an equivalent-security comparison.

Workloads: no-op, small JSON transformation, bounded CPU task, bounded output task, timeout and concurrent requests. Record hardware, OS, architecture, runtime versions, configuration, warm/cold state, sample count and raw results. Separate queue, compilation, provisioning and execution time. Report p50/p95/p99, throughput, failures, host RSS and CPU where measurable. Include supervisor and guest processes in resource accounting.

Initial targets (not results): warm library overhead under 5 ms median for a small workload; no mandatory external services; no unsupported policy accepted in the test matrix. Investigate a 30% resource reduction for compatible short-lived workloads only against a documented comparable baseline. Report tradeoffs and missed targets. Keep benchmark commands and raw data in the repository once implemented.

## Matched M1 echo baseline

The December 10, 2026 run used a MacBookPro18,3 with an Apple M1 Pro (10 cores, 32 GB RAM), arm64 macOS 27.2.1 (26B131), Rust/Cargo 1.100.1 and Wasmtime/wasmtime-wasi 48.0.11 in the Cargo bench profile.

Both paths execute the same 256-byte echo. The baseline calls Wasmtime's module, store and typed-function APIs directly. Both paths use the same engine, command validation and linker configuration, fresh store, memory limits, deadline worker and bounded stream capture. The Isolyn path also uses its registry, digest and request validation, and outcome construction. Wasmtime's persistent compilation cache is disabled on both paths.

Cold samples use 30 fresh processes per path and measure first invocation after preparation. First run includes engine construction, registration or prelinking, and the first execution. It excludes OS process launch and WAT parsing. Compilation measures Wasmtime's combined binary validation and JIT call on both paths. Total registration includes compilation and prelinking, with digest verification and registry work on the library path. Registration minus compilation is also recorded per sample. Warm execution uses a prelinked module and 30 warm-ups before 300 samples per path. Four independent engines each execute 100 calls per concurrent batch after warm-up. There are nine batches per path. The harness alternates path order.

```sh
cargo fetch --locked
cargo bench --bench echo --locked --offline --quiet > matched.csv
python3 benches/summarize.py matched.csv
```

The [Linux verification workflow](../.github/workflows/ci.yml) runs the same harness in a separate AMD64 Ubuntu 24.04 job with Rust 1.100.1. It saves the raw CSV, summary and runner metadata in the `m1-matched-linux-amd64-<attempt>` artifact. The first hosted Linux results are recorded below.

| Measure | Isolyn p50 / p95 / p99 | Direct Wasmtime p50 / p95 / p99 |
|---|---:|---:|
| Warm execution, µs | 66.46 / 96.83 / 107.83 | 66.17 / 92.67 / 98.21 |
| Cold execution, µs | 327.62 / 373.54 / 636.54 | 333.12 / 374.29 / 873.12 |
| Cold first run, µs | 1,495.96 / 1,745.46 / 1,948.00 | 1,505.62 / 1,881.17 / 5,731.92 |
| Cold registration or preparation, µs | 927.71 / 1,074.00 / 1,077.46 | 894.96 / 1,219.62 / 3,753.12 |
| Cold compilation, µs | 913.17 / 1,067.38 / 1,070.54 | 890.17 / 1,210.71 / 3,720.08 |
| Cold registration minus compilation, µs | 6.08 / 10.71 / 19.50 | 5.29 / 9.29 / 33.04 |
| Median concurrent throughput, runs/s | 21,830.0 | 21,385.4 |

The warm execution differences were +0.29 µs (+0.4%), +4.17 µs (+4.5%) and +9.62 µs (+9.8%) at p50, p95 and p99. The cold execution differences were −5.50 µs (−1.7%), −0.75 µs (−0.2%) and −236.58 µs (−27.1%). Each percentage uses the corresponding direct Wasmtime percentile as denominator. These are differences of observed nearest-rank percentiles. With 30 cold samples, p99 is the maximum, and the large cold differences do not establish an advantage. All measured executions returned the expected bytes. [Raw matched samples](benchmarks/m1-matched-macos-arm64.csv)

The source and measurement SHA-256 digests identify the matched run.

```text
3c4d8d96668c1e2009c4b84b0de77a35b58eb02a436b4a57cd8cf2951f8709ec  Cargo.toml
91b8de7e39916bd3195eac4a106ddd2974be4e84dc5592fe34136f989ae73f30  Cargo.lock
6e78e4119f8b6363a040c1c8464fb06d6b8fbd282943e8afe9c1216b7d622f47  src/lib.rs
15188dbd86308ddd039ff2bf36e0b0bb35e1c2b76e8e13991d7a673f724abda8  src/deadline.rs
f42c913abba25fa6fd883ab41487b7bda144a3ae657ad5a4a451e31d1e58d865  src/output.rs
f7635b505fe90e6c31e3f7e8f5bd9ed5f82c408f2390fc1780113a90b7aabbeb  src/profile.rs
37b9234d29735608bfde3acba9bfc71a14557ae3afa3a0f3100b77c685bac79c  benches/echo.rs
5f33a7c86b11aa41fc397f260372adc49d33be1388cf1eada7ab23a75024944a  benches/summarize.py
e0e16aaba6aa01e281e19b6330f2fc3c187e23418ed08333d52b4a25c78f9990  tests/fixtures/echo.wat
55a3472e5da1e2db05514e6ce66eed41281a40432276b8181cd5de74f9aafaf0  docs/benchmarks/m1-matched-macos-arm64.csv
```

## Matched Linux echo baseline

On December 10, 2026, the hosted AMD64 Ubuntu 24.04 benchmark ran against commit `9f79b61b87974f63e11934b390cc01086b8d8c38` using Rust/Cargo 1.100.1 and Wasmtime/wasmtime-wasi 48.0.11. The VM reported two AMD EPYC 7763 vCPUs and about 7.75 GiB of RAM. The downloaded CSV contained 978 measurement rows. The repository summary script reproduced the CI summary exactly. [Benchmark job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411967852), [original CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/artifacts/16438254482), [raw samples](benchmarks/m1-matched-linux-amd64.csv), [runner environment](benchmarks/m1-matched-linux-amd64-environment.txt)

| Measure | Isolyn p50 / p95 / p99 | Direct Wasmtime p50 / p95 / p99 |
|---|---:|---:|
| Warm execution, µs | 221.22 / 375.54 / 1,057.67 | 222.27 / 409.42 / 1,165.07 |
| Cold execution, µs | 606.57 / 2,184.29 / 3,899.05 | 652.46 / 3,646.29 / 5,811.62 |
| Cold first run, µs | 2,389.57 / 4,154.79 / 5,684.78 | 2,399.47 / 5,245.73 / 7,540.81 |
| Cold registration or preparation, µs | 1,513.83 / 1,979.57 / 3,310.75 | 1,473.02 / 1,618.71 / 1,700.29 |
| Cold compilation, µs | 1,508.37 / 1,953.41 / 3,304.48 | 1,468.69 / 1,613.90 / 1,695.93 |
| Cold registration minus compilation, µs | 6.19 / 26.15 / 29.74 | 4.21 / 5.98 / 26.70 |
| Median concurrent throughput, runs/s | 5,902.7 | 5,935.6 |

Warm execution differences computed before rounding were −1.04 µs (−0.5%), −33.88 µs (−8.3%) and −107.40 µs (−9.2%) at p50, p95 and p99. Cold p99 represents the maximum of 30 samples. Four concurrent executors share two vCPUs in this run. The measurements describe one workload on one hosted VM. They do not establish competitive superiority. Linux ARM64 performance, HTTP and other workloads remain unmeasured.

The checksums identify the preserved CI files.

```text
cfc3719c7f5006cd8f84d9cb9055c1e90a776e9a21f3c481f75b76924cadcd2a  docs/benchmarks/m1-matched-linux-amd64.csv
b70e9bf3e01d16381e6db09e267e4fdaa76f1cd9c15fa0ba3c96cc3119f470b7  docs/benchmarks/m1-matched-linux-amd64-environment.txt
```

## Historical M1 library-only echo smoke run

The December 10, 2026 run used an Apple M1 Pro (10 cores, 32 GB RAM, MacBookPro18,3) on arm64 macOS 27.2.1 (26B131), Rust and Cargo 1.100.1, and Wasmtime and wasmtime-wasi 48.0.11. It used the Cargo bench profile and the default M1 limits. Each call echoed 256 bytes through a fresh store. The already registered module was reused for 20 warm-up calls and 100 sequential samples. Execution elapsed includes store setup, guest execution, output capture and cleanup. The registration sample includes digest verification, compilation and prelinking after engine initialization.

```sh
cargo fetch --locked
cargo bench --bench echo --locked --offline --quiet > echo.csv
```

| Metric | Observed |
|---|---:|
| Registration, one sample | 971,959 ns |
| Execution p50 | 61,250 ns |
| Execution p95 | 84,708 ns |
| Execution p99 | 145,083 ns |

Percentiles use nearest rank. All measured calls returned the expected bytes and success status. The command above used the original harness identified by the digests below. The current harness emits the matched format. [Historical raw samples](benchmarks/m1-echo-macos-arm64.csv)

The source SHA-256 digests identify the files used in this run.

```text
c1ac905370ced6f26efc1decaeebc53f21db2be4d55444a698800724cbd01f3a  Cargo.toml
91b8de7e39916bd3195eac4a106ddd2974be4e84dc5592fe34136f989ae73f30  Cargo.lock
654c716077a64a8df86ac9e601e6fd283bfbb4501b3ac7d3f5c09c5ba6895b31  src/lib.rs
663955d01db845c79d8a466bad823355a5b5d715be036e3f2c65b9b2312f8ef3  src/output.rs
c6af6424291323271c749dba3b77db8a802d83995875ff6c7ea9513577ba8c06  benches/echo.rs
e0e16aaba6aa01e281e19b6330f2fc3c187e23418ed08333d52b4a25c78f9990  tests/fixtures/echo.wat
```
