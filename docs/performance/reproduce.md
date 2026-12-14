# Reproducing the benchmarks

Every number in the [benchmarks](benchmarks.md) and the [competitive comparison](m5-competitive.md) comes from a script in this repository, run on a recorded machine. Each cites its run ID and raw data. This page tells you how to rerun them on your own machine or in your own fork, and how to compare the results fairly.

Absolute times depend heavily on the CPU, and hosted runners differ between runs. Medians moved 5–38% between sessions of the M5 comparison ([M5 §4.1](m5-competitive.md#41-performance-by-isolation-class-medians-across-the-three-sessions-of-each-system)). Compare ratios measured within one run, as the regression gate does. Do not compare your absolute times with ours. Report what you find either way, including results that contradict ours.

## What exists

| Benchmark | Measures | Harness | Where it runs |
|---|---|---|---|
| Matched echo | Isolyn's Wasmtime executor against direct Wasmtime, on the same module and inputs. Warm and cold execution, first run, registration and compilation, concurrent throughput. | `benches/echo.rs`, `benches/summarize.py` | Any machine. CI on every engineering change ("Matched echo (linux/amd64)" in `ci.yml`). |
| Managed engine | `Engine::execute` against the standalone checked executor | `benches/echo.rs -- --managed` | Any machine; CI |
| HTTP service | The library against HTTP on a persistent connection and on a fresh connection | `benches/service.rs`, `benches/summarize_service.py` | Any machine; CI |
| Regression gate | The four within-run ratios above, compared with the baseline for the same CPU model (decision D8) | `benches/regression.py`, [`m5-regression-baseline.json`](../benchmarks/m5-regression-baseline.json) | CI |
| Native gVisor | A fresh sandbox through Isolyn against direct `runsc` through the same launcher. Service overhead, and concurrency with one and two workers. | `gvisor::launcher` benchmark tests, `benches/summarize_native.py` | A prepared Linux AMD64 worker only: `gvisor-native.yml` |
| Competitors | Extism (in-process Wasm), nsjail and OpenSandbox (fresh sandboxes) | `benches/competitors/`, `competitors.yml`, `gvisor-native.yml` with `competitor` | Hosted runners only |
| Soaks | Sustained load on the Wasmtime service, or the native service | `benches/soak.py`, `soak.yml`, `gvisor-native.yml` with `soak_seconds` | Hosted runners |

## On your own machine (Wasmtime and HTTP)

These run unprivileged on Linux or macOS. They are the commands CI runs, apart from the toolchain prefix. From a clone, with Rust 1.100.1 (the version CI uses):

```sh
out=bench-results && mkdir -p "$out"
{
  git rev-parse HEAD
  uname -srm
  lscpu 2>/dev/null || { printf 'Model name: %s\n' "$(sysctl -n machdep.cpu.brand_string)"; sysctl hw.ncpu hw.memsize; }
  rustc -vV
  cargo -V
  sha256sum Cargo.lock 2>/dev/null || shasum -a 256 Cargo.lock
} > "$out/environment.txt"
cargo fetch --locked
cargo bench --bench echo --locked --offline --quiet > "$out/matched.csv"
python3 benches/summarize.py "$out/matched.csv" | tee "$out/summary.txt"
cargo bench --bench echo --locked --offline --quiet -- --managed > "$out/managed.csv"
cargo bench --bench service --features cli --locked --offline --quiet > "$out/service.csv"
python3 benches/summarize_service.py "$out/service.csv" | tee "$out/service-summary.txt"
```

Then compute the same ratios the regression gate uses:

```sh
python3 benches/regression.py check docs/benchmarks/m5-regression-baseline.json "$out"
```

The baseline holds entries per CPU model, read from the `Model name:` line of `environment.txt` (the macOS branch above writes one). On a CPU model without a baseline, the gate prints your four ratios without judging them. Compare them with the ratios recorded for hosted runners in the [evidence index](../benchmarks/README.md).

For a quiet measurement, close other work and plug in a laptop. Run the whole sequence at least three times, and report every run, not the best.

## In your own fork (hosted runners)

The workflows need no secrets. In a public fork, standard GitHub-hosted runners cost nothing; check your own plan before running them in a private repository.

| To reproduce | Run | Results |
|---|---|---|
| Matched echo, managed, HTTP service, regression ratios | `ci.yml` with "Run workflow" (dispatch runs the full scope) | Artifact `m1-matched-linux-amd64-N`: CSV files, summaries, `environment.txt`, `regression.txt` |
| Native gVisor matched, service and concurrency | `gvisor-native.yml` with default inputs. It runs only from the default branch of the repository it is in. | Artifact `gvisor-native-amd64-N`: `matched.csv`, `service.csv`, `concurrency.csv`, `summary.txt`, `verification.log`, `environment.txt` |
| nsjail or OpenSandbox comparison | `gvisor-native.yml` with `competitor: nsjail` or `opensandbox` | The same artifact, with `nsjail-*` or `opensandbox-*` files |
| Extism comparison | `competitors.yml` with `system: extism` | Its artifact |
| Service soak | `soak.yml`, or `gvisor-native.yml` with `soak_seconds` | Its artifact |

The native and competitor jobs need `sudo` on a fresh VM. They stage the pinned gVisor release `20261207.3` after checking its SHA-512, and run inside a transient systemd service with delegated cgroups. Do not run them on a machine you care about. The [gVisor reference](../reference/gvisor.md#native-verification) explains each step.

## Comparing fairly

- **Same machine, same run.** Every Isolyn figure we publish is paired with its direct-runtime control from the same run: direct Wasmtime, or direct `runsc` through the same launcher. Quote ratios or paired differences, not absolute times from different machines.
- **Record the environment.** `environment.txt` above, plus whether the machine was otherwise idle, and its power settings.
- **Nearest-rank percentiles.** The summary scripts use nearest rank. With 12 native samples, p95 and p99 are both the maximum. With 30 cold samples, p99 is the maximum. Do not read tails from small samples as stable.
- **Cold numbers include compilation.** Isolyn 0.1.0 has no persistent compilation cache, so the cold first run in a new process includes 49–113 ms of compilation per module on hosted runners ([M5 §1.4](m5-competitive.md#14-setup-and-compilation)).
- **Unfavourable results are results.** Our own records include Isolyn's weaknesses: Wasm tail latency, and nsjail being about 20 times faster per sandbox ([M5 §4.6](m5-competitive.md#46-isolyn-verified-weaknesses)).

## Reporting a reproduction

Open an issue with:
- the commands you ran;
- `environment.txt`;
- the raw CSV files, not just the summaries;
- the summary output.

Say which published figure you compared against, by its run ID. A structured "benchmark reproduction report" template and a folder for accepted community reproductions are planned for a later M7 stage; until then, a plain issue is right. We will link reproductions that contradict ours as readily as those that agree.
