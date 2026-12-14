# Example E3: backend jobs on WebAssembly and native Linux

A backend runs short jobs from a queue: validating order events, converting CSV exports and building reports. Most jobs are WASI modules. Some job types must run behind a separate kernel boundary, so the same converter also exists as a static Linux AMD64 binary that runs in a fresh gVisor sandbox. A worker drains the queue through one Isolyn service. Isolyn picks the runtime for each job from its requirements, refuses jobs the host cannot serve, and pushes back when the service is full.

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. The gVisor runtime needs a root worker on a dedicated, disposable Linux AMD64 host. Read the [limitations](../../docs/guide/limitations.md), the [threat model](../../docs/security/threat-model.md) and the [gVisor operator guide](../../docs/reference/gvisor.md) first.

## What it contains

| File | Role |
|---|---|
| `make-config.py` | Writes the operator configuration in one of two modes, pinning every artifact by SHA-256 |
| `worker.py` | Standard library only. It starts `isolyn serve`, and six threads drain `jobs.json` through `POST /v1/executions`. Each job ends `done`, requeued, dead-lettered or halted. `--check` compares every job with its expected disposition. |
| `jobs.json` | Twelve jobs. Six reports arrive at once, then four order and CSV jobs, a CSV job that requires gVisor, and a report that needs more memory than it is given. |

The workloads are the repository's maintained [example workloads](../workloads/): `order_router` (validation), `csv_to_json` (conversion) and `primes` (a CPU-bound report). Each is built both as a WASI module and as a static, non-PIE Linux executable.

| Mode | Runs on | Runtimes | Workloads |
|---|---|---|---|
| `portable` | Linux AMD64 or ARM64, or macOS ARM64, as your user (the platforms it is verified on) | Wasmtime | `validate-order`, `report` and `csv-to-json`, all on Wasmtime |
| `mixed` | Linux AMD64 with the [gVisor operator setup](../../docs/reference/gvisor.md), as root | Wasmtime and gVisor | as above, and `csv-to-json` also has a native variant for gVisor |

Both modes use the same policy: Wasmtime first, gVisor when a job requires it, `host_filesystem = "denied"` for every job, admission of 2 running and 1 waiting.

```text
  jobs.json -> worker.py (6 threads) -> isolyn serve 127.0.0.1:7343
                    ^      |                 |  policy: priority wasmtime, gvisor
       requeue on   |      |                 |  admission: 2 running + 1 queued
       queue_full --+      v                 v
                     done / dead letter   Wasmtime (in process)   gVisor (fresh sandbox per job,
                     / halt                                        static AMD64 ELF, mixed mode)
```

## Prerequisites

- Rust from rustup, with `rustup target add wasm32-wasip1`, and, for the native variant, `x86_64-unknown-linux-musl`.
- Python 3.9 or later. Only the standard library is used.
- For `mixed` mode only: a dedicated Linux AMD64 host prepared as described [below](#mixed-mode-the-gvisor-operator-setup). Never prepare a developer machine or a shared server this way.

## Run it from the repository (portable mode)

From the root of a clone:

<!-- verify: dev -->
```sh
cargo build --release --locked --features cli
(cd examples/workloads && cargo build --release --locked --target wasm32-wasip1)
python3 examples/job-worker/make-config.py portable examples/workloads/target/wasm32-wasip1/release
python3 examples/job-worker/worker.py --isolyn target/release/isolyn \
    --config examples/workloads/target/wasm32-wasip1/release/job-worker-portable.toml \
    --mode portable --check
```

## Run it with the published 0.1.0 release (portable mode)

<!-- verify: crate -->
```sh
cargo install isolyn --version 0.1.0 --locked --features cli
(cd examples/workloads && cargo build --release --locked --target wasm32-wasip1)
python3 examples/job-worker/make-config.py portable examples/workloads/target/wasm32-wasip1/release
python3 examples/job-worker/worker.py --isolyn "$(command -v isolyn)" \
    --config examples/workloads/target/wasm32-wasip1/release/job-worker-portable.toml \
    --mode portable --check
```

Or from the release archive for Linux AMD64 or ARM64, checked against the published `SHA256SUMS`:

<!-- verify: archive -->
```sh
target="$(uname -m)-unknown-linux-gnu"
base=https://github.com/aamirabid-org/isolyn/releases/download/v0.1.0
curl -fsSLO "$base/isolyn-0.1.0-$target.tar.gz"
curl -fsSLO "$base/SHA256SUMS"
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf "isolyn-0.1.0-$target.tar.gz"
(cd examples/workloads && cargo build --release --locked --target wasm32-wasip1)
python3 examples/job-worker/make-config.py portable examples/workloads/target/wasm32-wasip1/release
python3 examples/job-worker/worker.py --isolyn "isolyn-0.1.0-$target/isolyn" \
    --config examples/workloads/target/wasm32-wasip1/release/job-worker-portable.toml \
    --mode portable --check
```

## Execution flow

1. `make-config.py` hashes each artifact and writes `job-worker-portable.toml` or `job-worker-mixed.toml` next to the WASI builds.
2. `worker.py` starts `isolyn serve`. At startup the service checks every digest. In `mixed` mode it also opens the gVisor workers: it verifies the pinned `runsc` release, root ownership, the private scratch directory and cgroup delegation. If any of these fails, the service exits with status 2 before accepting a job.
3. Six threads take jobs from the queue. Each job states its own requirements. Order and standard CSV jobs require `network: denied`, which only Wasmtime provides. The isolated CSV job requires `isolation: gvisor_sandbox`.
4. On `queue_full` or `admission_timed_out`, a thread waits (50 ms, doubling, capped at 1 s) and submits the same job again. Every other response is final:

   | Response | Disposition |
   |---|---|
   | `succeeded` | `done` |
   | `guest_failed` | `dead_letter:invalid_input`. The workload rejected the input, so a retry cannot help. |
   | `timed_out`, `resource_exhausted` | `dead_letter:limits` |
   | `no_eligible_runtime`, `conflicting_requirements`, `unknown_workload`, … | `dead_letter:refused` |
   | `infrastructure_error` (including `cleanup_failed`), `capacity_quarantined`, `runtime_unavailable` | `halt`. Stop taking jobs and alert. |

5. Once the queue is drained, the worker checks that `/v1/health` reports `ok` with nothing in flight or quarantined. It then sends `SIGTERM` and requires exit status 0, which the service gives only when every execution's cleanup is confirmed.

## Expected results

Both columns were observed: `portable` in CI on Linux AMD64 and ARM64, and `mixed` on a native Linux AMD64 runner in [run 49359663789](https://github.com/aamirabid-org/isolyn/actions/runs/49359663789) ([evidence](../../docs/benchmarks/m7-l3-native-e3-49359663789.log)). That run used the binary built from `main` and the published v0.1.0 binary. In each column, everything except the last line is produced by Isolyn during the run. The CI runs behind it are listed in the [L3 acceptance record](../../docs/records/m7/M7_L3_ACCEPTANCE.md). Timings and the number of requeues vary between machines.

| Job | portable | mixed |
|---|---|---|
| `report-1` … `report-6` (count primes below 20,000,000) | All `done` on Wasmtime, output `1270607`. The service admits 3 of the 6 at once, so at least one submission meets `queue_full` and is requeued; `--check` requires that. | same |
| `order-routine`, `order-flagged` | `done` on Wasmtime: `auto_fulfil`; `require_approval`, `customs_check`, `hazmat_review` | same |
| `order-garbage` | `dead_letter:invalid_input`: `guest_failed`, with the workload's parse error on stderr | same |
| `export-standard` (requires `network: denied`) | `done` on Wasmtime | `done` on Wasmtime. gVisor provides sandbox-local networking, not total denial, so it is not eligible. |
| `export-isolated` (requires `isolation: gvisor_sandbox`) | `dead_letter:refused`: HTTP 422 `no_eligible_runtime`, with Wasmtime `unsupported` and gVisor `unavailable`. It is never run on Wasmtime instead. | `done` on gVisor: the native `csv_to_json` in a fresh sandbox, with output identical to the WASI build |
| `report-oversized` (100,000,000 with 32 MiB of memory) | `dead_letter:limits`: `resource_exhausted` | same |
| After the queue | `ok, in_flight 0, queued 0, quarantined 0`; `isolyn serve` exits 0 | same |
| `SIMULATED, not produced by this run: cleanup_failed -> halt` | **simulated** (see below) | **simulated** |

Two more refusals are real:
- `mixed` mode on a host without the gVisor setup refuses to start. `isolyn check` exits 2 with `configuration rejected: gvisor worker: …` (checked in CI on Linux AMD64). On macOS the message is `gVisor requires a Linux AMD64 worker` (observed by hand on macOS ARM64).
- A job's requirement is never relaxed to make it fit. In portable mode, `export-isolated` is refused, not run on Wasmtime.

**Simulated: `cleanup_failed`.** An execution whose cleanup cannot be confirmed keeps its capacity quarantined, and the service reports `degraded`. This example cannot safely produce that state, so the worker's handling is shown with a hand-written response and labelled `SIMULATED` in the output. Real cleanup failures were produced by fault injection on disposable hosted runners. See [M5 cleanup fault verification](../../docs/reference/gvisor.md#m5-cleanup-fault-verification) and run [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465). In those runs, a scratch directory that could not be removed returned `cleanup_failed` with `original_outcome: timed_out`. Health then reported one quarantined slot, and that slot stayed charged until the service stopped. The [M6 native suite](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966) repeated the fault injection on the release revision.

## Mixed mode: the gVisor operator setup

`mixed` mode runs the gVisor half of this example. It needs everything the [gVisor operator guide](../../docs/reference/gvisor.md#operator-boundary) requires. None of it is optional:

1. **A dedicated, disposable Linux AMD64 host or VM** with cgroup v2, `seccomp` `trap` support, and no production routes or credentials. Isolyn's gVisor worker runs as root.
2. **The pinned gVisor release `20261207.3`**, with the archive checked against its published SHA-512 before extraction:

   ```text
   archive  https://storage.googleapis.com/gvisor/releases/release/20261207.3/x86_64/gvisor.tar.bz2
   sha512   6cad8708a0adcbf4e197749c8e32247f0ece8f9c9871182a96a09f32688aded71b5511fae22e7091d99153d478de6037518b4fffac47f4bd28fa35388914f6b9
   ```

   Install `runsc` and `gvisor-bin/` into a root-owned directory (mode 0755, files 0555) on a filesystem not mounted `noexec`. Isolyn also verifies each binary's own hash when it opens a worker.
3. **A private scratch directory**, root-owned, mode 0700.
4. **A delegated cgroup v2 parent** with `cpu`, `memory` and `pids` enabled for children and a writable `cgroup.kill`, holding no processes itself.
5. **Private network and mount namespaces** for the service, with only `lo` up.
6. **Static, non-PIE executables.** Build the workloads with:

   ```sh
   (cd examples/workloads && RUSTFLAGS="-C target-feature=+crt-static -C relocation-model=static" \
       cargo build --release --locked --target x86_64-unknown-linux-musl)
   ```

Then, as root inside that boundary:

```sh
python3 examples/job-worker/make-config.py mixed examples/workloads/target/wasm32-wasip1/release \
    examples/workloads/target/x86_64-unknown-linux-musl/release RUNSC_DIR SCRATCH CGROUP_PARENT
python3 examples/job-worker/worker.py --isolyn ISOLYN \
    --config examples/workloads/target/wasm32-wasip1/release/job-worker-mixed.toml --mode mixed --check
```

The repository's [native workflow](../../.github/workflows/gvisor-native.yml), run with `example: e3`, is the executable reference for this setup. It runs on a fresh GitHub-hosted `ubuntu-24.04` VM. It verifies and stages the release under `/var/lib`, then starts a transient systemd service with `Delegate=yes`, `PrivateNetwork=yes`, `PrivateMounts=yes`, a 2-CPU quota, 2 GiB of memory and 512 tasks. Inside that service, [`scripts/verify-gvisor-host.sh`](../../scripts/verify-gvisor-host.sh) checks every condition above before it writes the configuration. It then runs the worker twice: with the binary built from the revision, and with the published v0.1.0 release binary after checking it against `SHA256SUMS`. That workflow runs only from `main`. It passed in [run 49359663789](https://github.com/aamirabid-org/isolyn/actions/runs/49359663789): with each binary, 12 jobs checked and 0 differences. `export-isolated` succeeded on gVisor with output identical to the WASI build, and sandbox state (workload cgroups, scratch entries and mounts, processes) was the same before and after. [Evidence](../../docs/benchmarks/m7-l3-native-e3-49359663789.log).

## Why Isolyn here

Compared with calling Wasmtime in-process for some jobs and `runsc` for others:

**What Isolyn adds**

- **One request and result shape for both runtimes.** The worker has one code path, and a job moves between runtimes by changing its requirements, not its code.
- **Runtime selection by guarantee, with refusal.** A job that requires a gVisor sandbox is never run on Wasmtime because gVisor is missing. The decision is returned with the reason for each runtime.
- **Bounded admission with immediate backpressure.** The service holds at most `max_in_flight + max_queued` jobs, and anything more gets `queue_full` at once. Under contention, overload was rejected in 0.47 ms at the median, with no hidden queueing. [M5 §4.3](../../docs/performance/m5-competitive.md#43-isolyn-native-service-concurrency-and-overhead)
- **Cleanup as part of the result.** A gVisor job's capacity is released only after the workload cgroup, runtime state, scratch mounts and files are confirmed gone. If that cannot be confirmed, the capacity stays quarantined and the result says so.
- **Pinned artifacts and a fail-closed start.** A changed binary, or a gVisor host that does not meet the operator boundary, stops the service from starting.

Doing this directly means owning two lifecycles: Wasmtime instances, and `runsc` bundles, cgroups and teardown. It also means writing two sets of limit handling, and an admission policy across both.

**What it costs** (measured, with runs)

- **A fresh gVisor sandbox per job.** For a static AMD64 echo, the median of 12 fresh sandboxes was 88.8 ms through Isolyn and 87.3 ms through direct `runsc`. That was the native gVisor run on the release revision `e58625d`: runsc `20261207.3` (systrap), root worker in a delegated cgroup, hosted Ubuntu 24.04 AMD64 runner with 4 vCPU (AMD EPYC 9V74). Twelve samples per path on one runner show that Isolyn adds little to `runsc`, not a precise overhead. [Run 48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966), [evidence](../../docs/benchmarks/m6-native-public-48844182966.log)
- **Against a host-kernel jail.** In M5, nsjail 3.6 started a fresh jail for the same four static executables in about 5 ms, against about 100 ms for a fresh Isolyn gVisor sandbox. nsjail ran with Linux namespaces and cgroup v2 limits, without a seccomp policy, and its guest calls the host kernel. These are different isolation classes: the comparison measures cost, not which is safer, and nsjail does not provide what gVisor's user-space kernel does. [M5 §2](../../docs/performance/m5-competitive.md#2-fresh-sandbox-per-execution-nsjail-36-vs-isolyn-gvisor)
- **The HTTP service.** For a WASI echo on a persistent connection, the median paired difference over the library was 113 µs. `benches/service.rs` on the release revision `e58625d`, hosted Ubuntu 24.04 AMD64 runner (4 vCPU AMD EPYC 9V74, client and server on the same runner): a 256-byte WASI echo, 300 uncontended paired trials after 30 warm-up runs, path order rotated each trial. The figure is the median of the per-trial differences (HTTP minus library), not the difference of the two medians. [Run 48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880), [evidence](../../docs/benchmarks/m6-public-baseline-48843753880.log). Around a gVisor sandbox, the service added about 1.3 ms to a 75 ms sandbox in M5 (run 48705306765, 2 vCPU). [M5 §4.3](../../docs/performance/m5-competitive.md#43-isolyn-native-service-concurrency-and-overhead)
- **Compilation** of each WASI module per worker at every start: 49–113 ms per module. [M5 §1.4](../../docs/performance/m5-competitive.md#14-setup-and-compilation)

**Limitations and trade-offs**

- **gVisor needs a root worker** on Linux AMD64, with the operator setup above. There is no ARM64 or macOS gVisor support, and no rootless mode.
- **No warm sandboxes.** Every gVisor job pays the sandbox start and teardown.
- **Networking.** gVisor jobs get sandbox-local loopback, never external networking. Jobs that need total denial can only use Wasmtime. There is no egress policy.
- **Wasmtime jobs run inside the service process.** The service binds loopback only and has no authentication.
- **The worker's backoff is simple.** It has no dead-letter storage, persistence or exactly-once guarantee. Those belong to your queue, not to Isolyn.

## What this example does not show

- A real queue (SQS, Redis, Postgres): `jobs.json` stands in for it.
- Jobs that need network access, files or secrets. Isolyn 0.1.0 provides none of them.
- Producing a real `cleanup_failed` (see the simulated label above), or a gVisor worker becoming `runtime_unavailable`.
- Containers, OCI images or dynamically linked binaries. The native runtime accepts only static, non-PIE AMD64 ELF executables.
- Scaling beyond one host.
