# M5 competitive comparison

Method, pinned versions and limits: [M5_C1_COMPETITORS.md](M5_C1_COMPETITORS.md)
(approved 2026-12-11; §7 governs statistics, lifecycle phases and
verification). Results are grouped by isolation class and never combined into
a single ranking. Every number below comes from hosted GitHub runners; raw
samples are under [benchmarks/](benchmarks/README.md).

Status: Extism and nsjail complete; OpenSandbox in progress. Tier C (microVMs)
awaits a separate addendum: the KVM probe showed `/dev/kvm` usable on hosted
runners ([session 1](benchmarks/m5-kvm-probe-linux-amd64-48700978340.txt),
[session 2](benchmarks/m5-kvm-probe-linux-amd64-48702063455.txt)).

## 1. In-process WebAssembly: Isolyn library vs Extism v1.42.0

**What is compared.** The same four workloads, built from one shared library
(`examples/workloads/src/lib.rs`), on the same input files
(`benches/competitors/inputs/`). Isolyn runs them as WASI command modules on
Wasmtime 48.0.11; Extism runs them as plugins built with `extism-pdk` 1.4.1 on
Wasmtime **50.0.4**. This is a product-level comparison (engine version,
wrapper, ABI and defaults together), not a measurement of wrapper overhead.
Isolyn was not upgraded to match.

Paths:

- `isolyn/fresh`: Isolyn's only mode; every call gets a new instance.
- `extism/fresh`: a new plugin instance from a compiled module per call; the
  comparable path.
- `extism/reuse`: one instance for all calls, Extism's common use. Guest
  memory persists between calls, so it is **not isolation-equivalent** and is
  shown for completeness.

Sessions: runs
[48702969441](https://github.com/aamirabid-org/isolyn/actions/runs/48702969441)
(AMD EPYC 9V45),
[48705311105](https://github.com/aamirabid-org/isolyn/actions/runs/48705311105)
(AMD EPYC 9V74) and
[48705315732](https://github.com/aamirabid-org/isolyn/actions/runs/48705315732)
(Intel Xeon 6975P-C). Each: 10 rounds alternating system order, 200 samples
per path and workload per round after 20 warm-up calls, so n = 2,000 per path
per session. Outputs and statuses were byte-identical across systems for every
workload in every session.

### 1.1 Latency (µs, per session)

| Workload | Path | Median s1 / s2 / s3 | p95 s1 / s2 / s3 | p99 s1 / s2 / s3 |
|---|---|---|---|---|
| echo | isolyn/fresh | 134.9 / 206.2 / 80.2 | 938 / 1,081 / 1,030 | 1,849 / 2,253 / 2,205 |
| echo | extism/fresh | 176.9 / 253.1 / 133.0 | 257 / 356 / 210 | 1,002 / 1,326 / 1,165 |
| echo | extism/reuse | 5.1 / 10.4 / 8.9 | 35 / 45 / 23 | 47 / 76 / 45 |
| csv-to-json | isolyn/fresh | 384.9 / 557.9 / 325.5 | 433 / 911 / 568 | 725 / 1,349 / 900 |
| csv-to-json | extism/fresh | 399.1 / 579.5 / 391.8 | 551 / 748 / 574 | 647 / 797 / 637 |
| csv-to-json | extism/reuse | 173.3 / 260.7 / 199.6 | 280 / 412 / 352 | 321 / 450 / 374 |
| primes | isolyn/fresh | 462.3 / 609.8 / 507.5 | 749 / 720 / 569 | 1,247 / 1,357 / 1,058 |
| primes | extism/fresh | 528.8 / 754.6 / 586.3 | 716 / 1,057 / 800 | 774 / 1,108 / 880 |
| primes | extism/reuse | 323.8 / 472.9 / 412.1 | 472 / 734 / 580 | 505 / 785 / 641 |
| order-router | isolyn/fresh | 137.7 / 203.2 / 78.4 | 187 / 270 / 144 | 410 / 789 / 707 |
| order-router | extism/fresh | 162.4 / 231.5 / 122.6 | 221 / 281 / 175 | 293 / 301 / 204 |
| order-router | extism/reuse | 9.4 / 13.9 / 10.9 | 14 / 25 / 15 | 20 / 38 / 28 |

95% bootstrap intervals for each median, and the full output, are in
[m5-competitor-extism-summary.txt](benchmarks/m5-competitor-extism-summary.txt).
The medians' intervals are narrow (typically ±1–3 µs); the spread *between*
sessions is 29–93% and follows the CPU model, so absolute numbers are
reported per session, not pooled.

### 1.2 Paired differences (isolyn/fresh minus extism/fresh)

From per-round medians (the two systems ran back to back in each round on
the same runner and inputs); median and 95% bootstrap interval, µs:

| Workload | s1 | s2 | s3 | Verdict |
|---|---|---|---|---|
| echo | −38.3 [−49.6, −30.2] | −43.1 [−53.0, −30.3] | −48.5 [−62.1, −47.1] | Isolyn faster at the median |
| csv-to-json | −7.3 [−15.5, −4.6] | −22.3 [−27.9, −9.9] | −63.3 [−73.1, −59.9] | Isolyn faster at the median |
| primes | −65.9 [−76.8, −49.5] | −151.6 [−156.5, −130.1] | −80.1 [−84.2, −72.0] | Isolyn faster at the median |
| order-router | −24.0 [−29.3, −20.2] | −28.8 [−30.6, −26.7] | −43.2 [−46.1, −40.9] | Isolyn faster at the median |

Every interval excludes zero and the direction holds in all three sessions.
The magnitude varies by a factor of up to 9 between sessions (csv-to-json),
so only the direction is claimed.

### 1.3 Tails: an Isolyn weakness

Isolyn's p95 and p99 are worse than Extism's fresh path on echo (p95 about
4× higher), csv-to-json (p99) and order-router (p99), in every session. The
median advantage does not hold in the tail. The cause has not been
investigated; candidates are Isolyn's per-call Store and WASI context
construction, output capture and allocation. Recorded as an open item for M6,
together with the missing compilation cache (§1.4).

### 1.4 Setup and compilation

Each round is a new process, so setup is measured ten times per session
(medians; ms):

| Step | Isolyn s1 / s2 / s3 | Extism s1 / s2 / s3 |
|---|---|---|
| Engine creation | 0.22 / 0.20 / 0.21 | (inside compile) |
| Compile, first process on the runner | echo 49.1 / 65.9 / 59.0; csv-to-json 75.6 / 100.3 / 90.9; primes 50.3 / 67.5 / 60.7; order-router 84.5 / 113.0 / 101.4 (one module each) | 110.0 / 167.0 / 136.8 (one module with all four exports) |
| Compile, later processes | same as above: no cache | 2.0–2.4 (Wasmtime's on-disk cache) |
| Instantiate a plugin | (per call; in the latency figures) | 0.26 / 0.26 / 0.28 |

Extism enables Wasmtime's compilation cache by default
(`PluginBuilder::with_cache_disabled` turns it off), so only its first
process on a runner pays for compilation. Isolyn has no persistent
compilation cache and recompiles each artifact in every new process. The
execution latencies above are unaffected: both sides instantiate from an
already-compiled module. Clean-runner build time (s1): Isolyn bench and
workloads 222 s; Extism host 355 s and plugin 10 s.

### 1.5 Enforcement, observed

Identical in all three sessions
([s1](benchmarks/m5-competitor-extism-linux-amd64-48702969441-checks.txt)):

| Check | Isolyn | Extism |
|---|---|---|
| 200 MB allocation, 64 MiB limit | `ResourceExhausted` in about 0.1 ms | `oom` error in about 0.06 ms |
| Spinning guest, 50 ms deadline | `TimedOut` at 50.2 ms | `timeout` at 50.5 ms |
| 1 MiB of output | 64 KiB kept, `truncated` flagged | **all 1 MiB returned; no output limit** |
| Outbound HTTP | no socket imports exist | host function denied: "HTTP request to http://example.com/ is not allowed" |
| Host files | no preopened directories | built without WASI; no filesystem imports |

Extism's network control is an allow-list on a host function it provides;
Isolyn's is the absence of any network import. Both denied the attempt; they
are different mechanisms.

### 1.6 Operational record

Both run in-process as the calling user, with no service, privileges or
infrastructure. Harness integration: Extism host 177 lines and plugin
47 lines; Isolyn bench 147 lines. Extism's plugin model needs workloads
written against its PDK (exports, its memory ABI); Isolyn runs unmodified
WASI command modules (stdin/stdout). Extism offers host functions, an HTTP
allow-list, persistent plugin state and many language SDKs, none of which
Isolyn has.

### 1.7 Provenance

The `extism` 1.42.0 crate's `.cargo_vcs_info.json` names commit
`1a5bde176874640d111e4047baa8087438a1917e` (checked in CI) and reports
`"dirty": true`: the crate was packaged from a tree with uncommitted changes,
so the crate is not byte-for-byte the tagged source. Dependencies are locked
in `benches/competitors/extism/{host,plugin}/Cargo.lock` and verified by
Cargo's checksums. Reproduce with the `extism` job of
`.github/workflows/competitors.yml`; `summarize.py` takes the session
directories after `gunzip` of the sample files.

## 2. Fresh sandbox per execution: nsjail 3.6 vs Isolyn gVisor

**What is compared.** One new sandbox per execution, the same four static
AMD64 executables and inputs, the same delegated cgroup on the same runner,
root inside the verification service. nsjail 3.6 (`f784755`) puts the guest
in Linux namespaces with cgroup v2 limits and **shares the host kernel**;
Isolyn runs it under gVisor (runsc `20261207.3`, systrap), whose guest talks
to a user-space kernel. These are **different isolation classes**: this
section measures what each costs, not which is safer.

Paths, rotated in order every round:

- `nsjail`: one `nsjail --mode o` process per execution: `--chroot` to a
  directory holding only the executable, `--user/--group 65534`,
  `--time_limit 2`, cgroup v2 memory 64 MiB with zero swap, 32 PIDs, 1 CPU.
  nsjail's default seccomp policy is none (`Seccomp: 0` in the probe).
- `isolyn_http`: `isolyn serve` on loopback, one request per execution on a
  persistent connection; every request starts and deletes a fresh gVisor
  sandbox (2 s, 64 MiB, 64 KiB output).
- `isolyn_cli`: one `isolyn run` process per execution, which also loads the
  configuration, digests and registers the artifacts and creates the worker.

Sessions: runs
[48769633938](https://github.com/aamirabid-org/isolyn/actions/runs/48769633938)
(AMD EPYC 7763),
[48771418644](https://github.com/aamirabid-org/isolyn/actions/runs/48771418644)
(Xeon Platinum 8370C) and
[48771424485](https://github.com/aamirabid-org/isolyn/actions/runs/48771424485)
(Xeon Platinum 8573C). Each: 5 rounds × 20 samples, n = 100 per path and
workload per session, 1,200 samples per session, all `ok`. Outputs were
byte-identical across all three paths in every session.

Excluded, with evidence kept: run
[48766409159](https://github.com/aamirabid-org/isolyn/actions/runs/48766409159)
completed but every nsjail execution exited 255
([checks](benchmarks/m5-competitor-nsjail-linux-amd64-48766409159-invalid-checks.txt)).
Verbose runs in
[48768227031](https://github.com/aamirabid-org/isolyn/actions/runs/48768227031)
([diagnostics](benchmarks/m5-competitor-nsjail-linux-amd64-48768227031-diagnostics.txt))
showed nsjail creating the `/proc` mount point after switching to UID 65534,
which cannot write the root-owned chroot; the harness now creates the mount
point. That run also recorded three Isolyn samples as failed: the service
closes a keep-alive connection that sends nothing for 5 s
(`service.header_timeout_ms`), and the client did not reconnect. The client
now opens a new connection, outside the timed interval, after 4 s idle.
Earlier failed setups (48752502543, 48756606955) are in the
[Actions ledger](ACTIONS_LEDGER.md).

### 2.1 Latency (ms, per session)

| Workload | Path | Median s1 / s2 / s3 | p95 s1 / s2 / s3 | p99 s1 / s2 / s3 |
|---|---|---|---|---|
| echo | nsjail | 5.7 / 4.7 / 4.7 | 9.4 / 8.1 / 8.6 | 10.2 / 8.9 / 9.6 |
| echo | isolyn_http | 115.5 / 100.0 / 95.5 | 131.0 / 108.5 / 106.1 | 307.5 / 109.7 / 111.2 |
| echo | isolyn_cli | 265.5 / 269.1 / 256.7 | 277.1 / 277.5 / 268.1 | 281.1 / 284.8 / 290.5 |
| csv-to-json | nsjail | 7.1 / 5.5 / 5.3 | 10.0 / 9.4 / 8.2 | 10.1 / 10.0 / 9.0 |
| csv-to-json | isolyn_http | 120.4 / 103.2 / 100.7 | 130.8 / 112.4 / 108.0 | 134.6 / 120.1 / 120.2 |
| csv-to-json | isolyn_cli | 271.2 / 272.5 / 259.6 | 281.5 / 285.5 / 269.6 | 287.3 / 299.9 / 271.7 |
| primes | nsjail | 6.1 / 5.0 / 5.4 | 8.9 / 8.3 / 8.2 | 9.9 / 9.5 / 8.6 |
| primes | isolyn_http | 114.9 / 100.0 / 96.7 | 129.0 / 107.9 / 103.9 | 131.1 / 114.2 / 109.3 |
| primes | isolyn_cli | 264.4 / 270.1 / 257.4 | 273.0 / 281.0 / 270.2 | 287.3 / 294.5 / 572.6 |
| order-router | nsjail | 6.2 / 4.5 / 4.5 | 9.1 / 8.2 / 8.0 | 10.5 / 9.0 / 8.8 |
| order-router | isolyn_http | 114.9 / 99.7 / 95.8 | 123.7 / 109.0 / 101.1 | 135.3 / 113.3 / 102.6 |
| order-router | isolyn_cli | 265.3 / 269.6 / 255.9 | 280.1 / 280.6 / 265.6 | 300.0 / 295.9 / 277.5 |

Paired differences of per-round medians (`isolyn_http` minus `nsjail`), with
95% bootstrap intervals, are 90–114 ms for every workload in every session,
none including zero ([summary](benchmarks/m5-competitor-nsjail-summary.txt)).
The cross-session spread of medians is 18–20% for `isolyn_http`, 20–38% for
nsjail and about 5% for `isolyn_cli`.

**Finding: an nsjail execution is about 20 times faster than a fresh Isolyn
gVisor sandbox** (≈5 ms against ≈100 ms), consistently and well outside the
intervals. Almost all of Isolyn's time is gVisor sandbox startup and
teardown: the service's own reported execution time is within 0.6 ms of the
client's (medians 115.9/100.0/96.7 ms server against 116.5/100.6/97.2 ms
client), and the matched runsc baseline in [BENCHMARKS](BENCHMARKS.md)
measured Isolyn within a few percent of direct runsc through the same
launcher. `isolyn run` adds a further ≈155–170 ms per call for process start,
configuration, artifact digests and worker creation; a resident service
avoids it.

**Connection handling does not distort these figures.** On the
`isolyn_http` path the first request after a path switch can follow an idle
reconnect; the reconnect itself is outside the timing. For those requests
the client-minus-server overhead was 0.50–1.49 ms against a median of
0.50–0.54 ms for all others, on ≈100 ms executions.

### 2.2 Enforcement, observed

Identical in all three sessions
([s1](benchmarks/m5-competitor-nsjail-linux-amd64-48769633938-checks.txt),
[s2](benchmarks/m5-competitor-nsjail-linux-amd64-48771418644-checks.txt),
[s3](benchmarks/m5-competitor-nsjail-linux-amd64-48771424485-checks.txt)):

| Check | Isolyn (gVisor) | nsjail |
|---|---|---|
| Guest identity | UID/GID 65534, no capabilities, `NoNewPrivs` 1 | UID/GID 65534, no capabilities, `NoNewPrivs` 1 |
| Kernel seen by the guest | gVisor's (`4.19.0-gvisor`) | **the host's** (`7.0.0-…-azure`) |
| Syscall filter on the guest | gVisor Sentry (guest syscalls never reach the host kernel directly) | none by default (`Seccomp: 0`); nsjail supports Kafel policies, not configured here |
| Processes, host paths | own PID 1 only; no probed host path visible | own PID 1 only; no probed host path visible |
| Mounts | read-only root, own `/proc`, `/sys`, `/dev`, `/tmp` | read-only bind of the chroot, `/proc` |
| Environment | `HOME` only | empty |
| Network | `lo` only; loopback port refused; 1.1.1.1 unreachable | `lo` only; same outcomes |
| 200 MB allocation, 64 MiB | `resource_exhausted` after 159–199 ms | killed (exit 137) after 48–62 ms |
| Spinning guest | `timed_out` at a 50 ms deadline, 74–77 ms end to end | killed at 1,003–1,004 ms: `--time_limit` is whole seconds, so **a 50 ms deadline cannot be expressed** |
| 512 KiB of output | 64 KiB kept, `truncated` flagged | all 512 KiB returned; **no output limit** (harness cap 1 MiB not reached) |
| Cleanup | no workload cgroups or scratch left; health `in_flight` 0, `quarantined` 0 | no `NSJAIL.*` cgroups left |

Both enforce memory through cgroup v2 in the same delegated subtree. The
difference that matters is the boundary: an nsjail guest makes system calls
to the host kernel, so a host-kernel vulnerability reachable through them is
in scope; a gVisor guest's calls are served by the Sentry. That is a design
property of each system, not something these checks measure.

### 2.3 Operational record

| | Isolyn | nsjail |
|---|---|---|
| Build on a clean runner | part of the Isolyn build | apt build dependencies 12–13 s, `make` 26–27 s; links libprotobuf and libnl |
| Resident process | `isolyn serve`: listening in 0.15–0.18 s; idle 30 s: 0.000 CPU-s, RSS ≈12.5 MiB unchanged | none; one process per execution |
| First execution | HTTP 113–603 ms (first sandbox) | 9.4–9.8 ms |
| Privileges | root for runsc and cgroups (delegated service) | root for namespaces and cgroups (same service) |
| Configuration | one TOML file (artifacts pinned by digest, limits, policy) | command-line flags per execution |
| Harness | one 346-line Python harness drives both (`benches/competitors/nsjail/bench.py`) | |

nsjail is a mature, single-binary jail with fine-grained options (Kafel
seccomp policies, rlimits, mounts) and very low per-execution cost. It has no
service, admission control, artifact registry, output limit or sub-second
deadline; a caller building those around it would write them. Isolyn
provides those, and a user-space kernel between guest and host, at about
100 ms per fresh sandbox.

## 3. Container platform: OpenSandbox release-1.3.0, runc and gVisor (pending)
