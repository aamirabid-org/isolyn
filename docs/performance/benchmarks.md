# Benchmark plan

<!-- description: How Isolyn's overhead over direct Wasmtime and direct runsc is measured, with per-milestone results, the HTTP service cost, concurrency, soak runs and regression thresholds. -->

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

The [Linux verification workflow](../../.github/workflows/ci.yml) runs the same harness in a separate AMD64 Ubuntu 24.04 job with Rust 1.100.1. It saves the raw CSV, summary and runner metadata in the `m1-matched-linux-amd64-<attempt>` artifact. The first hosted Linux results are recorded below.

| Measure | Isolyn p50 / p95 / p99 | Direct Wasmtime p50 / p95 / p99 |
|---|---:|---:|
| Warm execution, µs | 66.46 / 96.83 / 107.83 | 66.17 / 92.67 / 98.21 |
| Cold execution, µs | 327.62 / 373.54 / 636.54 | 333.12 / 374.29 / 873.12 |
| Cold first run, µs | 1,495.96 / 1,745.46 / 1,948.00 | 1,505.62 / 1,881.17 / 5,731.92 |
| Cold registration or preparation, µs | 927.71 / 1,074.00 / 1,077.46 | 894.96 / 1,219.62 / 3,753.12 |
| Cold compilation, µs | 913.17 / 1,067.38 / 1,070.54 | 890.17 / 1,210.71 / 3,720.08 |
| Cold registration minus compilation, µs | 6.08 / 10.71 / 19.50 | 5.29 / 9.29 / 33.04 |
| Median concurrent throughput, runs/s | 21,830.0 | 21,385.4 |

The warm execution differences were +0.29 µs (+0.4%), +4.17 µs (+4.5%) and +9.62 µs (+9.8%) at p50, p95 and p99. The cold execution differences were −5.50 µs (−1.7%), −0.75 µs (−0.2%) and −236.58 µs (−27.1%). Each percentage uses the corresponding direct Wasmtime percentile as denominator. These are differences of observed nearest-rank percentiles. With 30 cold samples, p99 is the maximum, and the large cold differences do not establish an advantage. All measured executions returned the expected bytes. [Raw matched samples](../benchmarks/m1-matched-macos-arm64.csv)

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

On December 10, 2026, the hosted AMD64 Ubuntu 24.04 benchmark ran against commit `9f79b61b87974f63e11934b390cc01086b8d8c38` using Rust/Cargo 1.100.1 and Wasmtime/wasmtime-wasi 48.0.11. The VM reported two AMD EPYC 7763 vCPUs and about 7.75 GiB of RAM. The downloaded CSV contained 978 measurement rows. The repository summary script reproduced the CI summary exactly. [Benchmark job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411967852), [original CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/artifacts/16438254482), [raw samples](../benchmarks/m1-matched-linux-amd64.csv), [runner environment](../benchmarks/m1-matched-linux-amd64-environment.txt)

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

## M2 runtime checkpoint comparison

Built the unchanged matched harness from commit `9f79b61b87974f63e11934b390cc01086b8d8c38` and the local M2 checkpoint using separate Cargo target directories. Both used the Cargo bench profile, Rust/Cargo 1.100.1, Wasmtime/wasmtime-wasi 48.0.11, and macOS arm64 27.2.1 (26B131) on a MacBookPro18,3 with an Apple M1 Pro, 10 cores and 32 GB RAM. Ran the two prebuilt executables in M1/M2, M2/M1, M1/M2 order, with the direct Wasmtime control in every run. No build overlapped the timed trials. The [combined raw CSV](../benchmarks/m2-runtime-checkpoint-macos-arm64.csv) contains 5,868 measurements tagged by revision and trial.

| Measurement, p50 / p95 / p99 unless noted | M1 Isolyn | M2 Isolyn |
|---|---:|---:|
| Warm execution, µs | 68.71 / 108.38 / 136.88 | 64.62 / 101.04 / 126.33 |
| Cold execution, µs | 333.00 / 420.25 / 722.21 | 300.12 / 366.71 / 702.38 |
| Cold first run, µs | 1,420.75 / 1,750.58 / 1,859.17 | 1,328.17 / 1,613.12 / 2,298.92 |
| Cold registration, µs | 861.96 / 1,061.21 / 1,249.42 | 803.92 / 1,019.42 / 1,128.12 |
| Cold compilation, µs | 857.79 / 1,052.17 / 1,242.42 | 795.62 / 1,007.17 / 1,088.54 |
| Median concurrent throughput, runs/s | 22,060.5 | 22,783.1 |

Percentiles pool the three trials per revision using nearest rank. Isolyn warm p50 moved −5.9%, while the direct control moved −5.5% from 68.17 to 64.42 µs. The Isolyn cold first-run p99 rose 23.7%, and the direct control's rose 21.1%. These p99s are the maxima of 90 first-run samples per path. This comparison did not isolate a runtime-abstraction regression. The observed cold-tail increase and workload scope warrant retaining the samples.

To reproduce, use the same Rust toolchain in the checkout containing the M2 candidate. Extract the M1 sources, build each executable independently, and run the binaries in the order above.

```sh
work=$(mktemp -d)
mkdir "$work/m1"
git archive 9f79b61 | tar -x -C "$work/m1"
cargo +1.100.1 fetch --locked
CARGO_TARGET_DIR="$work/target-m1" cargo +1.100.1 bench --manifest-path "$work/m1/Cargo.toml" \
  --bench echo --locked --offline --no-run --message-format=json > "$work/m1.json"
CARGO_TARGET_DIR="$work/target-m2" cargo +1.100.1 bench --bench echo --locked --offline \
  --no-run --message-format=json > "$work/m2.json"
for revision in m1 m2; do
  python3 -c 'import json, sys; print(next(x["executable"] for line in sys.stdin if (x := json.loads(line)).get("target", {}).get("kind") == ["bench"]))' \
    < "$work/$revision.json" > "$work/$revision.path"
done
"$(cat "$work/m1.path")" > "$work/m1-1.csv"
"$(cat "$work/m2.path")" > "$work/m2-1.csv"
"$(cat "$work/m2.path")" > "$work/m2-2.csv"
"$(cat "$work/m1.path")" > "$work/m1-2.csv"
"$(cat "$work/m1.path")" > "$work/m1-3.csv"
"$(cat "$work/m2.path")" > "$work/m2-3.csv"
```

The SHA-256 digests identify the benchmark data and M2 source snapshot.

```text
237eb484754a22b49cd9bbc1dab94ef624491e5b6f7d7cb688f22ff73cdc822c  docs/benchmarks/m2-runtime-checkpoint-macos-arm64.csv
91b8de7e39916bd3195eac4a106ddd2974be4e84dc5592fe34136f989ae73f30  Cargo.lock
56c0d716704f4e32db5630edbcf3eddef5805979b8fc711fe39b367bc2d97320  src/lib.rs
a66ab5233a8638ef725c5b550846af213feae5210cb2ae141f1f7f0d5387530b  src/backend.rs
c8e23ba8a8ae714274335e5a83a8e861812bdde5bfa09b2745c76614240123d5  src/backend/tests.rs
a73dc5ad23d43fe7790604412fa9f7af1b2104c76f92ee50bd2c6f2015723ca4  src/wasmtime_backend.rs
37b9234d29735608bfde3acba9bfc71a14557ae3afa3a0f3100b77c685bac79c  benches/echo.rs
```

## M2 runtime checkpoint Linux

Hosted Linux AMD64 repeated the matched echo harness on commit `ba05a814771d6865b97898ffb511df429c0b3ad4`. Both M1 and M2 used two AMD EPYC 7763 vCPUs, Rust/Cargo 1.100.1 and the same locked Wasmtime dependencies on separate hosted runners. The 978 measurement rows reproduce the GitHub artifact summary exactly. [CI job](https://github.com/aamirabid-org/isolyn/actions/runs/48623367863/job/149427351183) · [Original artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48623367863/artifacts/16444796901) · [Raw CSV](../benchmarks/m2-checkpoint-linux-amd64.csv) · [Runner metadata](../benchmarks/m2-checkpoint-linux-amd64-environment.txt)

| Measure | M1 Isolyn / direct Wasmtime | M2 Isolyn / direct Wasmtime |
|---|---:|---:|
| Warm p50, µs | 221.22 / 222.27 | 223.85 / 222.87 |
| Warm p95, µs | 375.54 / 409.42 | 378.38 / 366.27 |
| Warm p99, µs | 1,057.67 / 1,165.07 | 1,091.46 / 1,099.35 |
| Cold execution p50, µs | 606.57 / 652.46 | 642.32 / 660.59 |
| Cold execution p95, µs | 2,184.29 / 3,646.29 | 2,984.39 / 4,286.04 |
| Cold execution p99, µs | 3,899.05 / 5,811.62 | 3,723.58 / 4,335.32 |
| Cold registration p50, µs | 927.71 / 894.96 | 1,555.01 / 1,529.82 |
| Cold compilation p50, µs | 913.17 / 890.17 | 1,540.07 / 1,525.21 |
| Median concurrent throughput, runs/s | 5,902.7 / 5,935.6 | 5,904.5 / 5,810.4 |

The warm Isolyn median rose 2.63 µs (+1.2%) between runs. Its within-run difference from direct Wasmtime moved from −1.04 to +0.98 µs. Cold execution p95 rose on both paths. The cold registration increase largely tracked compilation, which rose 68.6% for Isolyn and 71.3% for the direct control. With one hosted run per revision and no randomized run order across revisions, the cold-tail difference cannot be attributed to the abstraction. The workload produced similar warm latency and throughput.

The Linux regression run on `61f05c1` recorded median concurrent batch throughput of 15,297.5 runs/s for Isolyn and 15,396.6 runs/s for direct Wasmtime. The 978 measurements reproduce the workflow summary with `python3 benches/summarize.py docs/benchmarks/m2-final-wasmtime-linux-amd64.csv`. These measurements cover the Wasmtime harness. The native runner used a separate harness and lifecycle. [CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48649786267/artifacts/16459275441) · [Raw CSV](../benchmarks/m2-final-wasmtime-linux-amd64.csv) · [Runner metadata](../benchmarks/m2-final-wasmtime-linux-amd64-environment.txt)

## Matched native runsc baseline

The manual [native verification workflow](../../.github/workflows/gvisor-native.yml) prepares a matched benchmark using the static AMD64 echo fixture and pinned `runsc`. It alternates the Isolyn executor and direct invocation through the same launcher. Both paths use the same prepared ELF bytes, generated OCI profile, cgroups, pipe handling, 256-byte payload, and teardown. The direct path omits the public registry lookup, requirement checks and result wrapper. Keeping the launcher in both paths holds the security work constant.

The harness warms each path once, then records 12 paired end-to-end timings. Each measured call starts and deletes a fresh sandbox. Timing excludes the initial open and registration. It includes bundle preparation, runtime startup, workload execution and confirmed cleanup. Each measured call checks the exit code and exact stdout. The December 11, 2026 run used gVisor `20261207.1` with systrap, Rust 1.100.1 and a two-vCPU AMD EPYC 7763 GitHub-hosted AMD64 runner on Linux 7.0.0-1020-azure. Lifecycle diagnostics were disabled for both timed paths. [Run 48644320868](https://github.com/aamirabid-org/isolyn/actions/runs/48644320868) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48644320868/artifacts/16454792243) · [Raw timings](../benchmarks/m2-native-linux-amd64.csv) · [Runner metadata](../benchmarks/m2-native-linux-amd64-environment.txt)

| Path | Median | P95 | P99 |
|---|---:|---:|---:|
| Isolyn | 122.363 ms | 157.906 ms | 157.906 ms |
| Direct runsc through the same launcher | 125.671 ms | 147.655 ms | 147.655 ms |

The difference between medians was −3.308 ms (−2.63%) and the median within-pair difference was −3.540 ms. P95 and P99 both select the largest observation by nearest rank. Both tail differences are +10.251 ms (+6.94%). From the recorded timed intervals, 12 divided by summed execution seconds gives 8.06 runs/s for Isolyn and 7.82 runs/s for direct runsc. These are serial rates derived from the samples. Native concurrent and full-job wall-clock throughput remain unmeasured.

The acceptance repeat used the same pinned runtime, kernel version and harness on a two-vCPU AMD EPYC 9V45 runner. The fixture was rebuilt from the approved network-test revision `61f05c1`. The echo path and timed profile were unchanged. Retain the two runs separately because the hosted CPU and fixture binary differ. [Repeat run](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408/artifacts/16457432392) · [Raw timings](../benchmarks/m2-native-linux-amd64-48650505408-matched.csv) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48650505408-environment.txt)

| Acceptance repeat | Median | P95 | P99 | Serial sample rate |
|---|---:|---:|---:|---:|
| Isolyn | 90.482 ms | 134.157 ms | 134.157 ms | 10.48 runs/s |
| Direct runsc through the same launcher | 90.807 ms | 107.840 ms | 107.840 ms | 10.74 runs/s |

The repeat's median difference was −0.325 ms (−0.36%) and its median within-pair difference was −0.784 ms. Both tail differences were +26.317 ms (+24.40%). Neither run provides enough observations for a stable tail comparison or a conclusion about abstraction overhead beyond the reported sample differences.

The benchmark covers one static echo artifact, fixed input and limits, a fresh sandbox for every call, and two prior warm-up invocations. The direct path shares the launcher, so this measures the added public executor work within an end-to-end timing. Both paths include the same namespace, cgroup and lifecycle work. Timing excludes process-wide startup, registration, a queue and warm sandbox reuse. Hosted CPU scheduling, setup noise and the small sample limit inference about either path.

Dispatch the native workflow from the reviewed `main` commit. On an operator-prepared AMD64 verification host, use the five `ISOLYN_*` settings in the [native run instructions](../reference/gvisor.md#test-coverage) and set `ISOLYN_NATIVE_BENCHMARK` to the output CSV path.

```sh
cargo test --release --locked --lib -- --ignored --exact gvisor::launcher::tests::matched_runsc_benchmark --test-threads=1
```

Recompute the median, nearest-rank tails, median difference, percentage difference, paired difference and serial sample rate from either native CSV.

```sh
python3 - docs/benchmarks/m2-native-linux-amd64.csv <<'PYTHON'
import csv
import math
import statistics
import sys
from collections import defaultdict

samples = defaultdict(dict)
with open(sys.argv[1], newline="") as source:
    for row in csv.DictReader(source):
        trial = int(row["trial"])
        elapsed = int(row["elapsed_ns"])
        trials = samples[row["path"]]
        assert elapsed > 0 and trial not in trials
        trials[trial] = elapsed
assert set(samples) == {"isolyn", "direct_runsc"}
assert all(set(trials) == set(range(1, 13)) for trials in samples.values())

medians = {}
for path, trials in samples.items():
    values = sorted(trials.values())
    medians[path] = statistics.median(values)
    p95, p99 = (values[math.ceil(q * len(values)) - 1] for q in (0.95, 0.99))
    print(path, "median/P95/P99 ms", *(x / 1e6 for x in (medians[path], p95, p99)),
          "serial runs/s", len(values) * 1e9 / sum(values))
delta = medians["isolyn"] - medians["direct_runsc"]
paired = [samples["isolyn"][i] - samples["direct_runsc"][i] for i in range(1, 13)]
print("median difference ms", delta / 1e6, "percent", 100 * delta / medians["direct_runsc"])
print("median paired difference ms", statistics.median(paired) / 1e6)
PYTHON
```

### All matched runs, M2 to M6

*Added 2026-12-15.* Earlier summaries of this benchmark counted six, then seven
matched runs. That count was incomplete in two ways. The analysis script found
its datasets by a filename pattern that missed the two files above without a
run ID in their names (runs 48644320868 and 48663732481). Separately, nine
completed runs had kept their samples only in GitHub Actions artifacts and
were not recorded here. The datasets of all nine are now committed, unchanged,
and the full count is 17 runs. The earlier summaries understated the observed
range: the highest Isolyn median relative to direct runsc was 5.81%, not 1.8%.

The matched test completed in 17 of the native workflow's 48 runs. The other 31
did not produce a matched dataset:

- in 11 failed runs, the native test step failed before the matched test ran;
- 5 failed runs were nsjail or OpenSandbox comparisons, which skip the native
  test step;
- 5 runs were cancelled during checkout or the native build;
- 10 successful runs used other suites (native soak, nsjail and OpenSandbox
  comparisons, example E3).

Runs 48697141863 and 48700306392 are included although their workflows failed.
In both, the matched test passed with all 12 pairs, and the failure came
afterwards in `concurrent_runsc_benchmark`, a separate test that does not write
the matched file. The matched test checks every timed call's outcome, exit code
and exact output before recording it, so a recorded pair is a pair that
completed on both paths.

All 17 runs use the same harness: the test function is byte-identical at every
revision (SHA-256 `845e4c1a7d82…`). Each uses the static echo fixture built at
its revision, one warm-up per path and 12 alternating pairs. The runs differ in
runner CPU, vCPU count, runsc release and Isolyn revision, so each is reported
on its own and no estimate is pooled across them.

| Run | Revision | Runner | runsc | Isolyn | Direct runsc | Difference | Exact Wilcoxon p |
|---|---|---|---|---:|---:|---:|---:|
| [48644320868](https://github.com/aamirabid-org/isolyn/actions/runs/48644320868) | M2 `24710d4` | AMD EPYC 7763, 2 vCPU | `20261207.1` | 122.363 ms | 125.671 ms | −2.63% | 0.266 |
| [48650505408](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408) | M2 `61f05c1` | AMD EPYC 9V45, 2 vCPU | `20261207.1` | 90.482 ms | 90.807 ms | −0.36% | 0.910 |
| [48663732481](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481) | M3 `0af1f84` | AMD EPYC 9V45, 2 vCPU | `20261207.1` | 101.594 ms | 104.400 ms | −2.69% | 0.569 |
| [48666677742](https://github.com/aamirabid-org/isolyn/actions/runs/48666677742) | M3 `e32afe3` | AMD EPYC 7763, 2 vCPU | `20261207.1` | 127.055 ms | 125.682 ms | +1.09% | 0.424 |
| [48670765603](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603) | M3 `f902694` | AMD EPYC 9V45, 2 vCPU | `20261207.1` | 106.306 ms | 108.675 ms | −2.18% | 0.622 |
| [48681678003](https://github.com/aamirabid-org/isolyn/actions/runs/48681678003) | M4 `1696e45` | AMD EPYC 9V74, 2 vCPU | `20261207.1` | 116.364 ms | 109.977 ms | +5.81% | 0.034 |
| [48683779409](https://github.com/aamirabid-org/isolyn/actions/runs/48683779409) | M4 `6913fdf` | AMD EPYC 7763, 2 vCPU | `20261207.1` | 118.757 ms | 119.928 ms | −0.98% | 0.733 |
| [48689796628](https://github.com/aamirabid-org/isolyn/actions/runs/48689796628) | M5 `a78ac14` | AMD EPYC 9V45, 2 vCPU | `20261207.3` | 90.376 ms | 91.505 ms | −1.23% | 0.733 |
| [48691149076](https://github.com/aamirabid-org/isolyn/actions/runs/48691149076) | M5 `f8e45ec` | AMD EPYC 7763, 2 vCPU | `20261207.3` | 119.957 ms | 120.769 ms | −0.67% | 0.424 |
| [48697141863](https://github.com/aamirabid-org/isolyn/actions/runs/48697141863) | M5 `6363cd6` | Intel Xeon 6975P-C, 2 vCPU | `20261207.3` | 66.022 ms | 65.586 ms | +0.66% | 0.677 |
| [48700306392](https://github.com/aamirabid-org/isolyn/actions/runs/48700306392) | M5 `5f26f5e` | Intel Xeon 6975P-C, 2 vCPU | `20261207.3` | 75.203 ms | 74.076 ms | +1.52% | 0.266 |
| [48705306765](https://github.com/aamirabid-org/isolyn/actions/runs/48705306765) | M5 `09c738a` | Intel Xeon 6975P-C, 2 vCPU | `20261207.3` | 74.572 ms | 75.449 ms | −1.16% | 0.733 |
| [48779087576](https://github.com/aamirabid-org/isolyn/actions/runs/48779087576) | M5 `4a94c23` | Intel Xeon Platinum 8573C, 2 vCPU | `20261207.3` | 100.129 ms | 100.738 ms | −0.61% | 0.677 |
| [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465) | M5 `6764833` | Intel Xeon Platinum 8573C, 2 vCPU | `20261207.3` | 75.412 ms | 74.434 ms | +1.31% | 0.850 |
| [48813315707](https://github.com/aamirabid-org/isolyn/actions/runs/48813315707) | M6 `20dc650` | AMD EPYC 9V74, 2 vCPU | `20261207.3` | 99.992 ms | 100.292 ms | −0.30% | 0.677 |
| [48819530941](https://github.com/aamirabid-org/isolyn/actions/runs/48819530941) | M6 `46f25c5` | AMD EPYC 9V74, 2 vCPU | `20261207.3` | 98.105 ms | 98.627 ms | −0.53% | 0.622 |
| [48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966) | M6 `e58625d` (v0.1.0) | AMD EPYC 9V74, 4 vCPU | `20261207.3` | 88.821 ms | 87.286 ms | +1.76% | 1.000 |

Across these 17 historical runs, Isolyn's median ranged from 2.69% below to
5.81% above direct runsc. Sixteen within-run tests did not reach nominal
statistical significance at the 0.05 threshold. One run, on M4 development
revision `1696e45`, measured a 5.81% higher median execution time for Isolyn,
with an unadjusted exact Wilcoxon p-value of 0.034. No adjustment for multiple
comparisons was applied. These retrospective results do not establish
statistical equivalence, and results were not pooled across environments.

**Run 48681678003.** On revision `1696e45` (M4 development), an AMD EPYC 9V74
runner with 2 vCPUs and runsc `20261207.1`, Isolyn's median was 116.364 ms
against 109.977 ms for direct runsc. The cause of this difference is unknown.
Its p-value is unadjusted and comes from one of 17 retrospective within-run
tests of 12 pairs each. The result is not shown to be chance, and it is not
shown to be a regression either. It does not by itself indicate a persistent
disadvantage in the release: the next native run, on M4 revision `6913fdf`,
measured −0.98%, and the run on the v0.1.0 revision measured +1.76%, on
different runners.

The v0.1.0 figures (88.821 ms and 87.286 ms) measure the release revision
alone; the 17-run range describes development history across revisions and
runners. [All 48 workflow runs, with reasons](../benchmarks/m7-native-workflow-runs.csv) ·
[Inventory of the 17 datasets](../benchmarks/m7-native-matched-runsc-inventory.csv)

Recompute every row, and check that no dataset is missing, changed or
unlisted:

```sh
python3 scripts/m5-round-tests.py
python3 scripts/m5-round-tests.py --check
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

Percentiles use nearest rank. All measured calls returned the expected bytes and success status. The command above used the original harness identified by the digests below. The current harness emits the matched format. [Historical raw samples](../benchmarks/m1-echo-macos-arm64.csv)

The source SHA-256 digests identify the files used in this run.

```text
c1ac905370ced6f26efc1decaeebc53f21db2be4d55444a698800724cbd01f3a  Cargo.toml
91b8de7e39916bd3195eac4a106ddd2974be4e84dc5592fe34136f989ae73f30  Cargo.lock
654c716077a64a8df86ac9e601e6fd283bfbb4501b3ac7d3f5c09c5ba6895b31  src/lib.rs
663955d01db845c79d8a466bad823355a5b5d715be036e3f2c65b9b2312f8ef3  src/output.rs
c6af6424291323271c749dba3b77db8a802d83995875ff6c7ea9513577ba8c06  benches/echo.rs
e0e16aaba6aa01e281e19b6330f2fc3c187e23418ed08333d52b4a25c78f9990  tests/fixtures/echo.wat
```


## M3 managed-admission smoke benchmark

The local macOS ARM64 run compares `engine::Engine::execute` with one idle Wasmtime worker against `Executor::execute_checked`. Both reuse registered copies of the same WASI echo module, allocate the same 256-byte input before timing, use the same limits and check output and cleanup. The harness alternates ordering, warms each path 30 times and records 300 pairs per repetition. Registration, contended queueing and native dispatch are outside this measurement. [Environment and source digests](../benchmarks/m3-macos-arm64-environment.txt)

| Repetition | Managed p50 / p95 / p99 in µs | Checked p50 / p95 / p99 in µs | Median paired difference |
|---|---:|---:|---:|
| 1 | 76.041 / 119.375 / 152.625 | 76.166 / 111.041 / 159.041 | +0.126 µs |
| 2 | 62.500 / 97.250 / 140.209 | 62.917 / 93.959 / 128.458 | +0.063 µs |

Percentiles use nearest ranks. The paired difference is the median of managed minus checked for matching trial numbers. The change between repetitions and the tail variation limit what these samples establish about overhead. These are uncontended call measurements on one host. [First raw run](../benchmarks/m3-managed-macos-arm64-run1.csv) · [Second raw run](../benchmarks/m3-managed-macos-arm64-run2.csv)

The unchanged matched echo mode also ran as a regression check. It recorded warm p50 of 61.92 µs through the standalone Isolyn executor and 60.83 µs through direct Wasmtime. Median concurrent batch throughput was 22,939.5 and 22,869.4 runs/s respectively. This batch comparison used standalone executors. [Matched Wasmtime samples](../benchmarks/m3-matched-wasmtime-macos-arm64.csv)

```sh
cargo bench --bench echo --locked --offline --quiet -- --managed > managed.csv
cargo bench --bench echo --locked --offline --quiet > matched.csv
python3 benches/summarize.py matched.csv
```


### Hosted Linux managed regression

The hosted Linux AMD64 run on `9c0f0f1` used the same 300-pair uncontended harness. Managed latency was 66.470 / 215.014 / 1039.855 µs at p50 / p95 / p99. The standalone checked path measured 64.623 / 153.721 / 1067.958 µs. The median paired difference was +1.269 µs. The unchanged matched Wasmtime benchmark also completed, and its 978 sample rows reproduce the CI summary. Its median concurrent throughput was 14,508.0 runs/s through the standalone Isolyn executor and 14,858.6 runs/s through direct Wasmtime. The hosted measurements cover the reported runner and harness conditions. [Linux CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48664177819/artifacts/16465140406) · [Raw managed samples](../benchmarks/m3-managed-linux-amd64.csv) · [Raw Wasmtime samples](../benchmarks/m3-matched-wasmtime-linux-amd64.csv) · [Runner metadata](../benchmarks/m3-wasmtime-linux-amd64-environment.txt)

### Hosted native regression

The M3 native workflow repeated the existing per-backend benchmark on `0af1f84`. Over 12 fresh-sandbox pairs, the standalone native Isolyn executor measured 101.594 / 132.601 / 132.601 ms at p50 / p95 / p99. Direct runsc through the same launcher measured 104.400 / 129.520 / 129.520 ms. The median difference was −2.805 ms (−2.69%). This run exercises the native execution path used in M2. The managed selection and admission measurements above are separate. [Native CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481/artifacts/16462878454) · [Raw native timings](../benchmarks/m3-native-linux-amd64.csv) · [Runner metadata](../benchmarks/m3-native-linux-amd64-environment.txt)

### M3 acceptance regression

Revision `f902694` repeated both hosted benchmarks. In the managed Wasmtime harness, 300 uncontended pairs measured 106.050 / 146.175 / 210.028 µs through the engine at p50 / p95 / p99. The standalone checked path measured 104.519 / 155.836 / 910.779 µs, and the median paired difference was +1.343 µs. The matched Wasmtime batch recorded median concurrent throughput of 12,657.2 runs/s through the standalone Isolyn executor and 12,543.4 runs/s through direct Wasmtime. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48670755646) · [CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48670755646/artifacts/16465998905) · [Raw managed samples](../benchmarks/m3-managed-linux-amd64-48670755646.csv) · [Raw Wasmtime samples](../benchmarks/m3-matched-wasmtime-linux-amd64-48670755646.csv) · [Runner metadata](../benchmarks/m3-wasmtime-linux-amd64-48670755646-environment.txt)

The native acceptance run measured 12 fresh-sandbox pairs. The Isolyn executor measured 106.306 / 115.590 / 115.590 ms at p50 / p95 / p99, and direct runsc measured 108.675 / 115.650 / 115.650 ms. The median difference was −2.370 ms (−2.18%). The earlier run on `e32afe3` measured 127.055 ms and 125.682 ms, a difference of +1.373 ms (+1.09%). The sign changes between runs, so these samples show no consistent launcher overhead in either direction. Native concurrent throughput was not measured. [Native CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603/artifacts/16466823038) · [Raw native timings](../benchmarks/m3-native-linux-amd64-48670765603-matched.csv) · [Earlier raw timings](../benchmarks/m3-native-linux-amd64-48666677742-matched.csv)

## M4 service overhead

`benches/service.rs` compares three paths on one release build: an in-process `Engine::execute`, HTTP over one persistent connection, and HTTP with a fresh connection per request. All three use the same managed engine and echo workload. Each trial rotates the order of the paths. Latency uses 300 uncontended paired trials after 30 warm-up runs. Throughput uses nine batches in which four clients each send 100 requests. `benches/summarize_service.py` computes nearest-rank percentiles, median paired differences against the library path and median batch throughput from the raw CSV.

Revision `6913fdf` on a hosted Linux AMD64 runner (Intel Xeon 6975P-C, 2 vCPUs):

| Path | p50 µs | p95 µs | p99 µs | Median paired Δ µs | Median runs/s |
|---|---:|---:|---:|---:|---:|
| Library | 114.09 | 178.83 | 559.98 | +0.00 | 15,292.1 |
| HTTP, persistent connection | 166.74 | 277.21 | 916.81 | +52.83 | 8,532.0 |
| HTTP, fresh connection | 217.68 | 395.58 | 1,211.83 | +107.91 | 6,547.4 |

The raw samples reproduce these figures. The earlier run on `1696e45` measured median differences of +50.67 µs and +99.03 µs. The service adds about 50 µs per request on a reused connection and about 100 µs with connection setup. The benchmark client and server share two vCPUs, so the throughput figures include client cost and are not a capacity estimate. Native service overhead was not benchmarked. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48683721810) · [CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48683721810/artifacts/16473946927) · [Raw service samples](../benchmarks/m4-service-linux-amd64-48683721810.csv) · [Runner metadata](../benchmarks/m4-service-linux-amd64-48683721810-environment.txt) · [Earlier run](https://github.com/aamirabid-org/isolyn/actions/runs/48680889937)

The native run on the same revision measured 12 fresh-sandbox pairs. The Isolyn executor measured a median of 118.757 ms and direct runsc 119.928 ms, a median paired difference of −0.485 ms (−0.40%). [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48683779409) · [Raw native timings](../benchmarks/m4-native-linux-amd64-48683779409-matched.csv)


## M5 regression gate

Every full Linux CI run compares its benchmark with
[`m5-regression-baseline.json`](../benchmarks/m5-regression-baseline.json)
(`benches/regression.py`, decision D8). Hosted runners differ in speed, so
the gate never compares absolute times. It compares four ratios measured
within one run:

| Metric | Ratio |
| --- | --- |
| `warm_execution` | median Isolyn / median direct Wasmtime, warm executions |
| `cold_first_run` | median Isolyn / median direct Wasmtime, first runs |
| `http_persistent` | median per-trial HTTP over a persistent connection / library |
| `http_fresh` | median per-trial HTTP over a fresh connection / library |

A regression is the increase of a ratio over the baseline for the same CPU
model:

| Increase | Action |
| --- | --- |
| below 10% | recorded |
| 10–25% | notice: investigate |
| 25–50% | CI warning |
| 50–100% | CI warning: mandatory engineering review |
| 100% or more | job fails |

A run at 25% or more is measured again in the same job. It counts only if
the repeat confirms it (the smaller increase is used), so one noisy sample
cannot warn or fail. A CPU model with fewer than three baseline runs is
recorded but never gates.

The baseline was derived with `regression.py baseline` from the CI artifacts
of six runs on main. Five ran on Intel Xeon 6975P-C runners: 48683721810,
48685548174, 48688009800, 48689758520 and 48694600007. One ran on AMD EPYC
7763: 48692179006. The EPYC entry is provisional until it has three runs.
Checked one at a time against the baseline, the Xeon runs moved by at most
+10.6% (`cold_first_run` in 48685548174) and every other ratio by under 4%,
which leaves the 25% warning band well clear of run-to-run noise.

On the EPYC runner the HTTP ratios are 14% (persistent) and 5% (fresh)
higher than on the Xeon runners. This is why baselines are kept per CPU
model.

### Gate demonstration

On commit `fb6f17e`, the first gated run on main recorded every ratio
within ±7.1% of the baseline and passed ([run 48696702561](https://github.com/aamirabid-org/isolyn/actions/runs/48696702561),
[gate output](../benchmarks/m5-regression-linux-amd64-48696702561.txt)).

A throwaway branch, `demo/d8-injected-slowdown` (commit `615a227`, never
merged; the branch was deleted in M6, and the commit is kept by the tag
`evidence/d8-regression-gate-demo` and as a
[patch](../benchmarks/m5-d8-regression-gate-demo-615a227.patch)), added a 40 µs busy wait to `Executor::execute` and a 250 µs busy
wait to the HTTP execute handler. Its CI run measured once, held the result
as unconfirmed, measured again in the same job, and then:

| Metric | First run | Repeat | Counted | Result |
| --- | --- | --- | --- | --- |
| `warm_execution` | +58.7% | +46.3% | +46.3% | `::warning` (25–50% band) |
| `cold_first_run` | +2.9% | +8.4% | +2.9% | recorded |
| `http_persistent` | +160.9% | +144.6% | +144.6% | `::error`, job failed |
| `http_fresh` | +122.1% | +110.6% | +110.6% | `::error`, job failed |

The benchmark artifact was still uploaded, and `regression.py check` run
locally on that artifact reproduces the same output
([run 48696709767](https://github.com/aamirabid-org/isolyn/actions/runs/48696709767),
[artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48696709767/artifacts/16480290209),
[gate output](../benchmarks/m5-regression-injected-linux-amd64-48696709767.txt)).
The first run's +58.7% fell in the review band and the repeat's +46.3% in
the warning band. The gate counts the smaller of the two, which is how a
single noisy sample is kept from escalating a result.

## M5 Wasmtime service soak

`benches/soak.py` ran `isolyn serve` with the three example workloads as
WASI modules for 30 minutes of measured load at 20 requests per second
(seed 1), after a 60-second warm-up, on commit `5343d79` (AMD EPYC 9V45,
2 vCPUs). Configuration: two Wasmtime workers, two in flight, two queued.
The mix was 40% CSV conversion, 20% order routing, 15% prime sieves, 10%
requests that hit a 50 ms deadline, 10% clients that disconnect after 50 ms,
and 5% malformed requests.

| Measure | Result |
| --- | --- |
| Requests | 37,200; every one ended as expected for its kind |
| Disconnects | 3,619, each matched by a cancellation in the service log |
| RSS, idle before load / after load | 23,880 KiB / 24,020 KiB |
| RSS during load | median 24,016 KiB; first-half median 23,996, second-half 24,016; fitted trend −795 KiB per hour |
| RSS peak | 63,104 KiB during load, back to idle afterwards |
| Threads, descriptors (idle before / after) | 3 / 3, 16 / 16 |
| CPU | 12.0 s per 1,000 executions |
| Shutdown | clean, exit 0 |

RSS grew 0.3% from the start to the end of the load, below the 5%
investigation threshold. The peak is transient: it comes from instances of
concurrent executions and is released when they finish. So there is no
allocator retention, cache growth or warm-up effect left to explain, and no
leak.

[Run 48694614077](https://github.com/aamirabid-org/isolyn/actions/runs/48694614077) ·
[Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48694614077/artifacts/16479284973) ·
[Summary](../benchmarks/m5-soak-wasmtime-linux-amd64-48694614077-summary.txt) ·
[Samples](../benchmarks/m5-soak-wasmtime-linux-amd64-48694614077-samples.csv) ·
[Requests (gzip)](../benchmarks/m5-soak-wasmtime-linux-amd64-48694614077-requests.csv.gz) ·
[Runner metadata](../benchmarks/m5-soak-wasmtime-linux-amd64-48694614077-environment.txt)

## M5 admission contention

Run [48751811594](https://github.com/aamirabid-org/isolyn/actions/runs/48751811594)
(`soak.yml`, Intel Xeon Platinum 8573C, 2 vCPUs) ran `benches/admission.py`
against the Wasmtime service with `max_in_flight = 2` and `max_queued = 2`.
The workload is `primes` with input 2,000,000. A single client measured the
median service time (13.41 ms), giving an estimated capacity of
2 / 13.41 ms = 149.2 requests/s. Poisson arrivals at 0.5×, 1× and 2× that
rate then ran for 30 s each while `/v1/health` was sampled every 10 ms.

| Offered load | Requests | Succeeded | `queue_full` | Admission wait p50 / p95 / p99 (ms) | Latency p50 of successes | Rejection latency p50 / p99 / max (ms) |
|---|---|---|---|---|---|---|
| 0.5× (74.6/s) | 2,245 | 1,938 | 307 (13.7%) | 0.39 / 22.2 / 25.6 | 26.4 ms | 0.46 / 2.44 / 3.48 |
| 1× (149.2/s) | 4,427 | 2,324 | 2,103 (47.5%) | 16.0 / 24.1 / 25.4 | 43.9 ms | 0.47 / 2.44 / 8.15 |
| 2× (298.3/s) | 9,024 | 2,279 | 6,745 (74.7%) | 21.3 / 25.8 / 26.9 | 50.1 ms | 0.47 / 2.41 / 9.47 |

Across 8,319 health samples the peak was 2 in flight and 2 queued, never
above the bounds, and every request ended either succeeded or `queue_full`.
Throughput saturates at about 76–78 successful executions per second, not the
149 estimated: two CPU-bound executions plus the load generator share two
vCPUs, so concurrency does not scale linearly. With only two queue slots,
Poisson bursts are rejected even at half the estimated rate. This is the
bounded queue working as specified; operators should size `max_queued` and
expect capacity below `max_in_flight / service time` on small hosts.
Evidence: [summary](../benchmarks/m5-admission-wasmtime-linux-amd64-48751811594-summary.txt),
[requests](../benchmarks/m5-admission-wasmtime-linux-amd64-48751811594-requests.csv.gz),
[health](../benchmarks/m5-admission-wasmtime-linux-amd64-48751811594-health.csv.gz).

## M5 native service soak

Run [48751721963](https://github.com/aamirabid-org/isolyn/actions/runs/48751721963)
(`gvisor-native.yml` with `soak_seconds=900`, AMD EPYC 7763) drove the
`isolyn` service with the native example workloads at 4 requests/s for
15 minutes, inside the delegated root service. Every execution used a fresh
gVisor sandbox. The mix (seed 1) included deadline overruns, invalid requests
and client disconnects.

| Measure | Result |
|---|---|
| Requests | 3,840 (warm-up 240, load 3,600) |
| Outcomes | 2,912 succeeded, 386 timed out (deadline cases), 181 invalid requests, 361 disconnects |
| Disconnects vs cancellations | 361 vs 361 (360 cancelled while running, 1 rejected as cancelled before admission) |
| Service RSS | 10,304 KiB at load start, 10,332 KiB at load end (+0.3%); final idle 10,332 KiB |
| RSS trend during load | +108 KiB/h over 90 samples (range 32 KiB) |
| Threads / descriptors | 3 / 10 at baseline and at the end |
| Service CPU | 11.2 s for 3,433 executions (3.3 s per 1,000; runsc and Sentry processes are separate and not included) |
| Sandbox state before / after | 0 workload cgroups, 0 scratch entries, 0 scratch mounts, 0 stray processes in both snapshots |

Growth stayed below the 5% investigation threshold and no sandbox state
leaked. The positive trend is small but, over 15 minutes, cannot be
distinguished from allocator settling; it is a watch item for a longer native
soak, not a finding. The 30-minute Wasmtime soak showed a negative trend.
Evidence: [summary](../benchmarks/m5-soak-native-linux-amd64-48751721963-summary.txt),
[snapshots](../benchmarks/m5-soak-native-linux-amd64-48751721963-snapshots.txt),
[samples](../benchmarks/m5-soak-native-linux-amd64-48751721963-samples.csv),
[requests](../benchmarks/m5-soak-native-linux-amd64-48751721963-requests.csv.gz).

## M5 competitor comparison

Results against Extism, nsjail and OpenSandbox, with methods, raw samples,
enforcement checks and operational records, are in
[M5_COMPETITIVE.md](m5-competitive.md). They are reported per isolation class
and are not a single ranking. Each system ran in three hosted-runner
sessions. In summary:

- Isolyn's Wasmtime path was faster than Extism's fresh plugin path at the
  median on all four workloads, and worse in the tail.
- nsjail was about 20 times faster per execution than an Isolyn gVisor
  sandbox.
- Isolyn's gVisor path was 5–9 times faster than OpenSandbox's gVisor
  profile with a fresh sandbox per execution.
- Reused instances and sandboxes, which are not isolation-equivalent, were
  faster than every fresh path.

Tier C (microVMs) is deferred; Tier D is a written comparison only.

## M5 native concurrency and service overhead

Run [48705306765](https://github.com/aamirabid-org/isolyn/actions/runs/48705306765)
on `09c738a` (two-vCPU Xeon 6975P-C, gVisor `20261207.3` systrap), after the
disconnect correction. Every execution starts and deletes a fresh sandbox
running the static echo fixture.

Service overhead, 120 sandboxes per path:

| Path | Median | P95 |
| --- | --- | --- |
| Library (managed engine) | 75.07 ms | 85.69 ms |
| HTTP, persistent connection | 76.33 ms | 86.58 ms |
| HTTP, new connection per request | 76.06 ms | 82.49 ms |

The HTTP service added +1.26 ms (persistent) and +0.99 ms (new connection) at
the median, about 1.3% of a fresh sandbox.

Concurrency, three batches of six executions per configuration:

| Path | Workers | Clients | Median batch | Executions/s |
| --- | --- | --- | --- | --- |
| Engine | 1 | 1 | 483.6 ms | 12.41 |
| Engine | 1 | 2 | 915.5 ms | 13.11 |
| Engine | 1 | 4 | 1,894.1 ms | 12.67 |
| Engine | 2 | 1 | 462.0 ms | 12.99 |
| Engine | 2 | 2 | 721.4 ms | 16.63 |
| Engine | 2 | 4 | 1,446.1 ms | 16.60 |
| Direct launcher | 1 | 1 | 469.5 ms | 12.78 |
| Direct launcher | 2 | 2 | 699.4 ms | 17.16 |
| Direct launcher | 4 | 4 | 1,536.8 ms | 15.62 |

On two vCPUs, a second worker raises throughput by about a third (12.4 to
16.6 executions/s); four clients on two workers queue without further gain,
and four direct launchers are no faster than two. The engine was 2.9% (one worker) and 3.1% (two
workers) below the direct launcher at matched worker counts. The batches are small (three
per configuration), so these are indicative rates for one runner, not
capacity figures. The matched echo pair in the same run recorded 74.57 ms
(Isolyn) and 75.45 ms (direct runsc) medians over 12 sandboxes.

[Summary](../benchmarks/m5-native-linux-amd64-48705306765-summary.txt) ·
[Service samples](../benchmarks/m5-native-linux-amd64-48705306765-service.csv) ·
[Concurrency samples](../benchmarks/m5-native-linux-amd64-48705306765-concurrency.csv) ·
[Matched samples](../benchmarks/m5-native-linux-amd64-48705306765-matched.csv) ·
[Runner metadata](../benchmarks/m5-native-linux-amd64-48705306765-environment.txt) ·
[Test results](../benchmarks/m5-native-linux-amd64-48705306765-results.log)
