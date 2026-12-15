# M5 competitive comparison

<!-- description: Isolyn compared with Extism, nsjail and OpenSandbox on GitHub-hosted runners: latency by isolation class, enforcement, setup cost, and where each system is faster. -->

Method, pinned versions and limits: [M5_C1_COMPETITORS.md](../records/m5/M5_C1_COMPETITORS.md)
(approved 2026-12-11; §7 governs statistics, lifecycle phases and
verification). Results are grouped by isolation class and never combined into
a single ranking. Every number below comes from hosted GitHub runners; raw
samples are under [benchmarks/](../benchmarks/README.md).

Status: complete for M5. Tier B (Extism, nsjail, OpenSandbox) has three valid
sessions each. Tier C is deferred and Tier D is qualitative (§5).

> **Statistical wording corrected on 2026-12-15.** Some sentences below
> overstated the statistical evidence. Each one is corrected in place, and its
> original wording is quoted beside it. No measurement, magnitude or direction
> has changed.
>
> - **Samples within a round are not independent.** They share one process,
>   one warm-up and the runner's state at that moment, so rounds are the
>   independent unit. The per-median intervals in §1.1 treat every sample as
>   independent and therefore understate the uncertainty.
> - **Five rounds limit what can be concluded.** The nsjail and OpenSandbox
>   sessions have five rounds each. With five paired rounds, no two-sided test
>   can give p below 0.0625, and a bootstrap interval over five values is
>   essentially their minimum and maximum. "95% intervals, none including zero"
>   therefore claimed more than the data can support. What the data do show is
>   that all 15 rounds of each comparison, over three sessions, went the same way.
> - **One Extism cell is weak.** With rounds as the unit, Isolyn's lower median
>   holds decisively in 11 of the 12 workload and session cells. The exception
>   is csv-to-json in session 2: 9 of 10 rounds favored Isolyn, but the exact
>   Wilcoxon signed-rank p is 0.084, which is not significant at the usual
>   threshold.
>
> [`scripts/m5-round-tests.py`](https://github.com/aamirabid-org/isolyn/blob/main/scripts/m5-round-tests.py)
> recomputes these round-level checks from the preserved samples. It runs no
> benchmark. The raw samples, summaries and logs are unchanged.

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
[m5-competitor-extism-summary.txt](../benchmarks/m5-competitor-extism-summary.txt).
These intervals treat the 2,000 samples of a session as independent. Samples
in one round are not, so the intervals understate the uncertainty (corrected
2026-12-15; this sentence read "The medians' intervals are narrow (typically
±1–3 µs)"). The spread *between* sessions is 29–93% and follows the CPU
model, so absolute numbers are reported per session, not pooled.

### 1.2 Paired differences (isolyn/fresh minus extism/fresh)

From per-round medians (the two systems ran back to back in each round on
the same runner and inputs); median and 95% bootstrap interval, µs:

| Workload | s1 | s2 | s3 | Verdict |
|---|---|---|---|---|
| echo | −38.3 [−49.6, −30.2] | −43.1 [−53.0, −30.3] | −48.5 [−62.1, −47.1] | Isolyn faster at the median |
| csv-to-json | −7.3 [−15.5, −4.6] | −22.3 [−27.9, −9.9] | −63.3 [−73.1, −59.9] | Isolyn faster at the median; s2 weak (exact Wilcoxon p = 0.084 over 10 rounds) |
| primes | −65.9 [−76.8, −49.5] | −151.6 [−156.5, −130.1] | −80.1 [−84.2, −72.0] | Isolyn faster at the median |
| order-router | −24.0 [−29.3, −20.2] | −28.8 [−30.6, −26.7] | −43.2 [−46.1, −40.9] | Isolyn faster at the median |

Every bootstrap interval excludes zero, and the direction holds in all three
sessions. Under a distribution-free test over the 10 rounds, 11 of the 12
cells are decisive (p ≤ 0.004); csv-to-json in session 2 is not (p = 0.084).
(Corrected 2026-12-15; this paragraph previously stopped at "the direction
holds in all three sessions".) The magnitude varies by a factor of up to 9
between sessions (csv-to-json), so only the direction is claimed, and only
for these three sessions.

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
([s1](../benchmarks/m5-competitor-extism-linux-amd64-48702969441-checks.txt)):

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
([checks](../benchmarks/m5-competitor-nsjail-linux-amd64-48766409159-invalid-checks.txt)).
Verbose runs in
[48768227031](https://github.com/aamirabid-org/isolyn/actions/runs/48768227031)
([diagnostics](../benchmarks/m5-competitor-nsjail-linux-amd64-48768227031-diagnostics.txt))
showed nsjail creating the `/proc` mount point after switching to UID 65534,
which cannot write the root-owned chroot; the harness now creates the mount
point. That run also recorded three Isolyn samples as failed: the service
closes a keep-alive connection that sends nothing for 5 s
(`service.header_timeout_ms`), and the client did not reconnect. The client
now opens a new connection, outside the timed interval, after 4 s idle.
Earlier failed setups (48752502543, 48756606955) are in the
[Actions ledger](../project/actions-ledger.md).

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

Paired differences of per-round medians (`isolyn_http` minus `nsjail`) are
90–114 ms for every workload in every session, and all 15 rounds per workload
favor nsjail ([summary](../benchmarks/m5-competitor-nsjail-summary.txt)).
With five rounds per session, the bootstrap intervals in the summary are
essentially the range of the rounds (corrected 2026-12-15; this sentence
read "with 95% bootstrap intervals … none including zero").
The cross-session spread of medians is 18–20% for `isolyn_http`, 20–38% for
nsjail and about 5% for `isolyn_cli`.

**Finding: an nsjail execution is about 20 times faster than a fresh Isolyn
gVisor sandbox** (≈5 ms against ≈100 ms), consistently and well outside the
intervals. Almost all of Isolyn's time is gVisor sandbox startup and
teardown: the service's own reported execution time is within 0.6 ms of the
client's (medians 115.9/100.0/96.7 ms server against 116.5/100.6/97.2 ms
client), and across 17 historical matched runs in
[BENCHMARKS](benchmarks.md#all-matched-runs-m2-to-m6) Isolyn's median ranged
from 2.7% below to 5.8% above direct runsc through the same launcher, with 12
pairs per run, on different revisions and runners. One of the 17 within-run
tests had an unadjusted p-value below 0.05, and statistical equivalence was
not established (qualified 2026-12-15; run count and range corrected
2026-12-15, when the earlier count of seven runs was found incomplete). `isolyn run` adds a further ≈155–170 ms per call for process start,
configuration, artifact digests and worker creation; a resident service
avoids it.

**Connection handling does not distort these figures.** On the
`isolyn_http` path the first request after a path switch can follow an idle
reconnect; the reconnect itself is outside the timing. For those requests
the client-minus-server overhead was 0.50–1.49 ms against a median of
0.50–0.54 ms for all others, on ≈100 ms executions.

### 2.2 Enforcement, observed

Identical in all three sessions
([s1](../benchmarks/m5-competitor-nsjail-linux-amd64-48769633938-checks.txt),
[s2](../benchmarks/m5-competitor-nsjail-linux-amd64-48771418644-checks.txt),
[s3](../benchmarks/m5-competitor-nsjail-linux-amd64-48771424485-checks.txt)):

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

## 3. Container platform: OpenSandbox release-1.3.0 (runc and gVisor) vs Isolyn gVisor

**What is compared.** OpenSandbox is a sandbox platform: a Python control
server (`opensandbox-server` 1.3.0, commit `8408f65`) that creates Docker
containers, injects its `execd` agent into each, and exposes command and
file APIs through it. It ran on the runner's Docker 28.0.4 (containerd 2.4.2,
runc 1.5.3) with images pinned by digest (`busybox:musl` base with the same
static executables, `opensandbox/execd` and `opensandbox/egress` at
`release-1.3.0`). Its gVisor profile used the **same verified runsc release**
as Isolyn (`20261207.3`), registered as a Docker runtime. Isolyn ran its
gVisor profile in the delegated service on the same runner, between
OpenSandbox phases, rotating order every round.

Sharing runsc does not make the two gVisor results equivalent: OpenSandbox
runs a container image with a shell and its agent inside the sandbox, as
the image's default user (root in the container), on a Docker bridge
network; Isolyn runs one static executable as UID 65534 with no network.

Configuration (server TOML in each session's environment file): API key,
`publish_host = 127.0.0.1`, bridge networking, the example configuration's
dropped capabilities and `no_new_privileges`, `pids_limit` 4096, resource
limits `cpu: "1"`, `memory: 64Mi` per sandbox. For runc, every sandbox has a
deny-all `networkPolicy` enforced by the egress sidecar in `dns+nft` mode.
For gVisor, OpenSandbox **rejects any `networkPolicy`** ("gVisor does not
support the nftables rules required by the egress sidecar"), so its sandboxes
ran without one; this is documented behavior of the release, recorded here
rather than worked around.

Paths:

- `fresh`: create a sandbox, wait for `execd`, upload the input file, run
  `/w/<workload> < /tmp/in`, delete. One sandbox per execution: the path
  comparable to Isolyn's.
- `reused`: one sandbox per round; each execution uploads its input and runs
  the command. This is OpenSandbox's normal model and is **not
  isolation-equivalent**: state persists between executions.
- `isolyn_http`: as in §2.

Sessions: runs
[48773902790](https://github.com/aamirabid-org/isolyn/actions/runs/48773902790)
(AMD EPYC 7763),
[48773908355](https://github.com/aamirabid-org/isolyn/actions/runs/48773908355)
and
[48773914419](https://github.com/aamirabid-org/isolyn/actions/runs/48773914419)
(both AMD EPYC 9V74). Each: 5 rounds; per workload 50 fresh and 100 reused
executions per runtime and 100 Isolyn executions; 1,620 samples per session,
all `ok`, outputs byte-identical across all systems and paths.

Excluded, with evidence kept: run
[48770097451](https://github.com/aamirabid-org/isolyn/actions/runs/48770097451)
read each command's event stream to its end. `execd` keeps the stream open
for 200 ms after the completion event (`ApiGracefulShutdownTimeout`,
default 200 ms, `EXECD_API_GRACE_SHUTDOWN`), so every command phase in that
run included those 200 ms. Its enforcement checks are valid and agree with
the three sessions
([checks](../benchmarks/m5-competitor-opensandbox-linux-amd64-48770097451-excluded-checks.txt),
[phases](../benchmarks/m5-competitor-opensandbox-linux-amd64-48770097451-excluded-phases.csv.gz)).
Earlier setup failures (48767970938, 48768688310) and the two cancelled
sessions (48773417036, 48773422347) are in the [Actions ledger](../project/actions-ledger.md).

### 3.1 Latency (ms, per session)

`fresh` is create to delete; `reused` is upload plus command; Isolyn is the
HTTP round trip. Command time ends at `execd`'s completion event (§3.3).

| Workload | Path | Median s1 / s2 / s3 | p95 s1 / s2 / s3 | p99 s1 / s2 / s3 | n per session |
|---|---|---|---|---|---|
| echo | Isolyn gVisor | 119.7 / 96.7 / 98.0 | 129.4 / 119.6 / 108.4 | 138.6 / 171.9 / 116.7 | 100 |
| echo | OpenSandbox gVisor fresh | 612.3 / 820.6 / 839.8 | 645.3 / 1,140.1 / 894.6 | 652.5 / 1,356.8 / 990.2 | 50 |
| echo | OpenSandbox runc fresh | 1,942.7 / 2,270.7 / 2,210.9 | 1,976.5 / 2,549.2 / 2,488.0 | 1,980.6 / 2,874.2 / 2,587.3 | 50 |
| echo | OpenSandbox gVisor reused | 10.9 / 8.4 / 8.5 | 15.4 / 11.2 / 11.3 | 16.3 / 11.6 / 11.8 | 100 |
| echo | OpenSandbox runc reused | 4.5 / 3.7 / 3.7 | 6.1 / 14.4 / 4.6 | 15.0 / 41.6 / 9.6 | 100 |
| csv-to-json | Isolyn gVisor | 126.0 / 99.7 / 103.8 | 135.1 / 126.9 / 113.2 | 152.4 / 185.3 / 119.9 | 100 |
| csv-to-json | OpenSandbox gVisor fresh | 622.2 / 852.5 / 838.2 | 655.0 / 1,360.5 / 961.0 | 662.1 / 1,634.1 / 1,180.1 | 50 |
| csv-to-json | OpenSandbox runc fresh | 1,939.3 / 2,199.2 / 2,215.2 | 1,971.0 / 2,689.0 / 2,475.4 | 1,972.7 / 3,111.6 / 4,808.4 | 50 |
| csv-to-json | OpenSandbox gVisor reused | 16.9 / 11.1 / 11.8 | 21.1 / 13.7 / 14.0 | 21.4 / 15.2 / 15.4 | 100 |
| csv-to-json | OpenSandbox runc reused | 5.6 / 4.5 / 4.6 | 7.9 / 62.2 / 12.0 | 12.1 / 100.6 / 40.9 | 100 |
| primes | Isolyn gVisor | 119.6 / 95.0 / 100.3 | 129.5 / 112.1 / 109.2 | 132.8 / 145.2 / 114.3 | 100 |
| primes | OpenSandbox gVisor fresh | 616.1 / 874.1 / 833.2 | 644.0 / 1,390.2 / 1,200.7 | 648.8 / 1,510.7 / 1,411.0 | 50 |
| primes | OpenSandbox runc fresh | 1,944.7 / 2,225.2 / 2,224.3 | 1,996.8 / 2,814.0 / 2,797.0 | 2,002.6 / 3,123.9 / 3,091.2 | 50 |
| primes | OpenSandbox gVisor reused | 10.1 / 8.0 / 7.9 | 14.0 / 10.0 / 9.7 | 17.4 / 11.7 / 11.1 | 100 |
| primes | OpenSandbox runc reused | 4.8 / 3.9 / 4.0 | 6.3 / 52.0 / 22.9 | 8.5 / 198.3 / 65.9 | 100 |
| order-router | Isolyn gVisor | 120.0 / 96.7 / 99.6 | 127.8 / 114.2 / 111.1 | 130.5 / 160.4 / 119.1 | 100 |
| order-router | OpenSandbox gVisor fresh | 617.9 / 847.3 / 837.8 | 646.8 / 1,257.3 / 1,177.2 | 654.9 / 1,396.7 / 1,351.6 | 50 |
| order-router | OpenSandbox runc fresh | 1,942.5 / 2,256.8 / 2,218.4 | 1,980.2 / 2,988.2 / 2,304.3 | 1,990.4 / 3,343.4 / 2,395.5 | 50 |
| order-router | OpenSandbox gVisor reused | 10.1 / 7.7 / 7.8 | 12.7 / 9.8 / 9.7 | 14.7 / 10.2 / 11.0 | 100 |
| order-router | OpenSandbox runc reused | 4.6 / 3.6 / 3.7 | 5.4 / 15.6 / 4.5 | 6.1 / 52.1 / 60.7 | 100 |

Paired differences of per-round medians, fresh sandbox per execution. All 15
rounds per workload went the same way. With five rounds per session, the
bootstrap intervals in the summary are essentially the range of the rounds
(corrected 2026-12-15; this sentence read "with 95% bootstrap intervals,
none including zero")
([summary](../benchmarks/m5-competitor-opensandbox-summary.txt)):

- OpenSandbox gVisor fresh minus Isolyn: +493 to +497 ms (s1), +726 to
  +743 ms (s2), +722 to +744 ms (s3) across workloads.
- OpenSandbox runc fresh minus Isolyn: +1,822 to +1,829 ms (s1), +2,088 to
  +2,310 ms (s2), +2,103 to +2,137 ms (s3).

Cross-session spread of medians: Isolyn 23–25%, OpenSandbox fresh 12–31%,
reused 22–50%.

**Findings.**

- For a fresh sandbox per execution, Isolyn was 5–9 times faster than
  OpenSandbox with gVisor and about 15–23 times faster than OpenSandbox with
  runc, in every session.
- **The runc figures are not a runc-versus-gVisor comparison.** The runc
  profile carried the egress sidecar needed for a deny-all network policy;
  the gVisor profile could not have one. Creation took 1.6–1.9 s with the
  sidecar against 0.3–0.6 s without (§3.2). A runc profile without a network
  policy was not measured.
- In OpenSandbox's own model, a reused sandbox, an execution took 3.6–5.6 ms
  (runc) and 7.7–16.9 ms (gVisor): 22–27 times (runc) and 7–13 times
  (gVisor) faster than Isolyn's fresh sandbox. That speed comes from not creating a sandbox; it carries no
  per-execution isolation, and Isolyn has no equivalent mode.

### 3.2 Lifecycle phases, fresh sandbox (median ms; p95 in parentheses)

| Phase | OpenSandbox gVisor s1 / s2 / s3 | OpenSandbox runc s1 / s2 / s3 |
|---|---|---|
| Create (`POST /sandboxes`, returns when the container runs) | 311.9 (331.0) / 554.4 (936.8) / 553.5 (738.2) | 1,608.0 (1,629.3) / 1,883.0 (2,338.4) / 1,880.0 (2,093.7) |
| Ready (endpoint lookup, first `execd` answer, includes a new TCP connection) | 99.1 / 64.1 / 67.6 | 19.2 / 16.2 / 13.5 |
| Input upload (`/files/upload`) | 5.6 / 4.6 / 4.6 | 2.9 / 2.2 / 2.2 |
| Command to completion event (output arrives in the same stream; not separable) | 17.1 / 12.3 / 13.0 | 3.5 / 2.6 / 2.5 |
| Delete (`DELETE /sandboxes/{id}`; the container is gone when it returns) | 171.4 / 187.7 / 181.5 | 309.4 / 312.2 / 312.2 |
| **Total** | 616.8 / 845.7 / 836.6 | 1,942.6 / 2,236.8 / 2,218.4 |

Artifact preparation is the one-time image build (1–2 s per session) and is
not repeated per execution. Isolyn's equivalent split is its lifecycle
diagnostics (prepare, create, start, wait, delete), reported in the
[disconnect analysis](../records/m5/M5_NATIVE_DISCONNECT.md); its service-reported time was
within 0.6 ms of the client's in every session.

### 3.3 Completion event versus full event stream

Both are kept as separate measurements:

| Measurement | runc | gVisor | Source |
|---|---|---|---|
| Command to completion event, reused sandbox (median) | 2.1–2.7 ms | 6.6–8.8 ms | three sessions |
| Stream held open after the completion event (median) | 200.7–200.8 ms | 201.2–201.3 ms | three sessions, reused path (`stream_tail_ns`) |
| Command to end of stream, reused (median) | 202.8–203.5 ms | 208.1–210.3 ms | three sessions |
| Command to end of stream, fresh (median) | 202.7 ms | 210.7 ms | excluded run 48770097451 |

A client can use the result at the completion event. A client that reads
each stream to its end, as a generic SSE reader does, waits 200 ms more per
command and cannot reuse that connection until then. The delay is
configurable in `execd`; the default was measured.

### 3.4 Enforcement, observed

All findings below reproduced in all four sessions (the three above and the
excluded run): [s1](../benchmarks/m5-competitor-opensandbox-linux-amd64-48773902790-checks.txt),
[s2](../benchmarks/m5-competitor-opensandbox-linux-amd64-48773908355-checks.txt),
[s3](../benchmarks/m5-competitor-opensandbox-linux-amd64-48773914419-checks.txt).
Each is classified as **enforced**, **configuration behavior** (works as
configured or documented, but differs from Isolyn's limits),
**unsupported** (the capability is not available in that configuration) or
**not observed**.

| Check | OpenSandbox runc | OpenSandbox gVisor | Isolyn gVisor (§2) | Class |
|---|---|---|---|---|
| Container settings (`docker inspect`) | memory 64 MiB, 1 CPU, pids 4096, listed capabilities dropped, `no-new-privileges`, image default user (root) | same, runtime `runsc` | n/a: UID 65534, no capabilities, `NoNewPrivs` observed in the guest | configuration |
| Guest-side identity view | **not observed**: the probe, run as root in the container, signals every process it may; it ended its own command stream and `execd` stopped answering | same | observed | not observed |
| Outbound to 1.1.1.1:443 | probe: timed out; `nc`: failed | **connected** | unreachable (`lo` only) | runc: enforced; gVisor: **unsupported** (policy rejected) |
| Runner's own address, port 22 | failed | **reached; SSH banner returned** | not reachable | runc: enforced; gVisor: unsupported |
| DNS | `NXDOMAIN` (policy) | resolved | no network | runc: enforced; gVisor: unsupported |
| Docker bridge gateway, server port | failed | failed (the server listens on 127.0.0.1 only) | not reachable | inconclusive for gVisor: refusal by the listener, not by a policy |
| 200 MB allocation, 64 MiB limit | command failed, container `OOMKilled`, `execd` still answered | stream ended without a completion event; `OOMKilled`; **`execd` stopped answering** | `resource_exhausted`, sandbox removed | enforced; the limit covers the guest and `execd` together, so under gVisor the agent was lost with the guest |
| Spinning guest, 50 ms command timeout | `CommandTimeout` at 51–52 ms | `CommandTimeout` at 57–70 ms | `timed_out` at a 50 ms deadline | enforced |
| 2 MiB of output | streamed until the harness cap (1 MiB) | same | 64 KiB kept, `truncated` flagged | **no output limit**: the cap is the harness's |
| Sandbox TTL above the server maximum | rejected 400 | rejected 400 | n/a | enforced |
| Host bind mount `/etc` | rejected 400 (`allowed_host_paths` empty) | rejected 400 | no host mounts exist | enforced |
| Memory request of 1000Gi | **accepted** (202) | accepted | requests above the ceiling are rejected | configuration behavior: no per-request ceiling in this configuration; Docker applies the requested value |
| Unknown request field | **accepted** (202), ignored | accepted | rejected (`invalid_request`) | configuration behavior: lenient request parsing |
| Leftover containers after checks and after all rounds | none | none | none | enforced |

None of these is reported as a vulnerability. The gVisor network result is
OpenSandbox 1.3.0's documented limitation for its Docker gVisor profile; the
probe killing `execd` is a guest acting as root inside its own container and
affected only that sandbox; the accepted memory value and unknown field are
API strictness choices. Whether a stricter configuration exists for each
(for example a server-side resource ceiling, or a non-root command `uid`)
was not tested.

### 3.5 Operational record

| | OpenSandbox | Isolyn |
|---|---|---|
| Components | Python server (57 locked packages), Docker daemon and containerd, `execd` and egress images, a container image per workload set | one binary and a TOML file; runsc release |
| Setup on a clean runner | runsc runtime registration and Docker restart 5–10 s, image pulls 9–16 s, workload image 1–2 s, server install 13–16 s | part of the Isolyn build |
| Server ready | 0.9–1.4 s | 0.15–0.18 s (§2) |
| First execution after start | runc 1.9–2.4 s, gVisor 0.66–0.79 s (fresh sandbox) | 0.11–0.60 s (§2) |
| Idle 60 s | server 0.07 CPU-s, RSS ≈131 MiB; dockerd ≈87 MiB; containerd ≈43 MiB | `isolyn serve` 0.000 CPU-s over 30 s, RSS ≈12.5 MiB |
| Privileges | root to register runsc and restart Docker; the server needs the Docker socket (root-equivalent) | root for runsc and cgroups in a delegated service |
| Configuration | 28 (runc) and 31 (gVisor) lines of server TOML; one server per runtime profile | one TOML file |
| Loopback TCP connect (measured separately) | median 42–70 µs; one per lifecycle API call, one per fresh sandbox's first `execd` call | one per client connection |
| Harness | 501 lines of Python, standard library only | 60-line round runner reusing the nsjail harness |

OpenSandbox offers far more than Isolyn in its own domain: long-lived
interactive sandboxes, file and process APIs, snapshots, Kubernetes and
microVM back ends, network policy with egress control (runc), multiple
SDKs. It is built for agents that keep a sandbox for many commands. Isolyn
is built for one short, bounded execution per request with a fresh
sandbox each time; in that use it was faster, smaller and stricter about
limits, and it lacks every interactive and platform feature above.

## 4. Consolidated Tier B comparison

### 4.1 Performance by isolation class (medians across the three sessions of each system)

| Class | System and path | Echo per execution | Notes |
|---|---|---|---|
| In-process Wasm, fresh instance | Isolyn library (Wasmtime 48.0.11) | 80–206 µs | p95 about 1 ms: an Isolyn weakness (§1.3) |
| | Extism fresh plugin (Wasmtime 50.0.4) | 133–253 µs | Isolyn faster at the median on every workload |
| In-process Wasm, reused instance | Extism reuse | 5–10 µs | not isolation-equivalent; Isolyn has no such mode |
| Host-kernel namespaces, fresh jail | nsjail 3.6 | 4.7–5.7 ms | about 20 times faster than Isolyn gVisor |
| User-space kernel, fresh sandbox | Isolyn gVisor over HTTP | 96–120 ms | service adds about 1.3 ms over the library (§4.3) |
| | OpenSandbox gVisor fresh | 612–840 ms | 5–9 times slower than Isolyn |
| Container with egress sidecar, fresh | OpenSandbox runc fresh | 1.9–2.3 s | dominated by sidecar creation |
| Container, reused | OpenSandbox runc / gVisor reused | 3.7–4.5 / 8.4–10.9 ms | not isolation-equivalent |
| CLI process per execution | `isolyn run` (gVisor) | 257–269 ms | adds ≈155–170 ms over the service |

Hosted runners differ between sessions (AMD EPYC 7763, 9V45, 9V74; Intel Xeon
8370C, 8573C, 6975P-C); medians moved 5–38% between sessions, so ranges are
given rather than single values.

### 4.2 Enforcement differences

| Limit | Isolyn | Extism | nsjail | OpenSandbox |
|---|---|---|---|---|
| Deadline | per request, ms; observed 50 ms (Wasm) and 74–77 ms end to end (gVisor) | ms; observed 50.5 ms | whole seconds only (1,003 ms) | ms per command; 51–70 ms observed |
| Memory | Wasm store limit; gVisor cgroup | Wasm pages | cgroup v2 | container cgroup, shared with `execd` |
| Output | capped, truncation flagged | none | none | none |
| Network | none (Wasm imports absent; gVisor `lo` only) | host-function allow-list | empty namespace | runc: deny-all policy via sidecar; gVisor: no policy available |
| Guest identity | UID 65534, no capabilities | n/a | UID 65534, no capabilities | image default (root in the container), capabilities dropped |
| Syscall boundary | Wasm imports; gVisor Sentry | Wasm imports | host kernel, no default seccomp | runc: host kernel with Docker's seccomp; gVisor: Sentry |
| Request strictness | unknown fields and over-ceiling limits rejected | n/a (API types) | n/a (flags) | unknown fields ignored; no per-request resource ceiling |
| Cleanup verified | yes | n/a | yes | yes |

### 4.3 Isolyn native service, concurrency and overhead

From run [48705306765](https://github.com/aamirabid-org/isolyn/actions/runs/48705306765)
([BENCHMARKS](benchmarks.md#m5-native-concurrency-and-service-overhead)):
the HTTP service adds +1.26 ms (persistent connection) and +0.99 ms (new
connection) to a 75 ms fresh sandbox; two workers on two vCPUs give 16.6
executions/s against 12.4 with one; the engine is 2.9–3.1% below the direct
launcher. Admission contention (run 48751811594) rejects overload in
0.47 ms at the median with no hidden queueing, and the 15-minute native soak
(run 48751721963) ended with no leaked state (§ BENCHMARKS).

### 4.4 Developer experience and operations

| | Isolyn | Extism | nsjail | OpenSandbox |
|---|---|---|---|---|
| Workload form | unmodified WASI command or static AMD64 ELF; stdin/stdout | plugin against the PDK ABI | any Linux executable | any container image with a shell |
| Integration | Rust library, CLI, loopback HTTP JSON | library, many language SDKs | CLI flags or protobuf config | REST API, SDKs in five languages |
| Infrastructure | none beyond runsc for native | none | one binary | server, Docker, images, optional Kubernetes |
| Resident cost | ≈12.5 MiB, no idle CPU | in-process | none | ≈260 MiB across server, dockerd, containerd |
| Interactive or stateful sessions | no | plugin state | no | yes (its core use) |

### 4.5 Isolyn: verified strengths

- Fastest fresh-sandbox execution among the gVisor-based systems measured:
  5–9 times faster than OpenSandbox's gVisor profile on the same runsc
  release.
- Faster than Extism at the median for a fresh Wasm instance on all four
  workloads in the three sessions measured; csv-to-json in session 2 is weak
  (§1.2). This is not a general claim.
- The only system here that bounds output, and it flags truncation.
- Rejects unknown request fields and limits above the operator's ceilings.
- Small footprint: ≈12.5 MiB resident, no idle CPU, one configuration file.
- No network for guests by construction in both profiles; native guests run
  as UID 65534 with no capabilities.
- Verified cleanup and capacity accounting under disconnects, soaks and
  contention, within a running engine. The accounting is held in memory: after
  a crash or restart the operator must confirm that the host is clean
  ([troubleshooting](../guide/troubleshooting.md#cleanup_failed-and-degraded-health))
  (qualified 2026-12-15).

### 4.6 Isolyn: verified weaknesses

- About 20 times slower per execution than nsjail (≈100 ms against ≈5 ms);
  the cost is gVisor sandbox startup and teardown.
- Wasm tail latency: echo p95 around 1 ms against Extism's 0.21–0.36 ms (§1.3).
- No reuse or warm-sandbox mode: in their own models OpenSandbox's reused
  sandbox is 7–27 times faster than Isolyn's fresh gVisor sandbox, and
  Extism's reused instance 1.2–26 times faster than Isolyn's fresh Wasm
  instance (most on echo, least on primes).
- No persistent compilation cache: every new Isolyn process compiles each
  module again (49–113 ms), where Extism's on-disk cache brings later
  processes to 2.0–2.4 ms (§1.4).
- `isolyn run` costs ≈155–170 ms over the service per call.
- Narrow workload forms (WASI p1, static AMD64 ELF), no language SDKs, no
  interactive sessions, no network egress policy (only none or sandbox
  loopback).

### 4.7 Documented limitations and future research

Accepted on 2026-12-11 as limitations of the M5 comparison, not M5 blockers.
No further competitor sessions run in M5.

- OpenSandbox runc without a network policy (no sidecar) was not measured;
  it would separate runc's own cost from the sidecar's.
- Whether OpenSandbox offers a per-request resource ceiling or a non-root
  default command user in a stricter configuration was not tested.
- The guest identity view inside OpenSandbox was not captured (the probe's
  signal test ended its own stream); only `docker inspect` settings are
  recorded.
- Concurrency at client parallelism 1, 2 and 4 was measured for Isolyn only;
  competitor throughput under concurrency is unmeasured.
- microVM systems (Tier C) are unmeasured; deferred (§5).

### 4.8 Recommendations

1. Position Isolyn as a bounded, fresh-sandbox-per-request executor with
   strict limits, not as a general sandbox platform or a low-latency jail.
2. For native workloads the main cost is gVisor startup. Measure a
   pre-created (warm) sandbox pool that still gives each execution a fresh
   sandbox before considering any reuse mode; never reuse a sandbox across
   executions by default.
3. Investigate the Wasm p95 tail before any latency claim, and consider an
   opt-in, digest-keyed compilation cache.
4. Keep output caps, strict request parsing and digest pinning: they are the
   clearest differences from every system measured.

### 4.9 Positioning

**Product-level, not equivalent-isolation, comparisons.** No pair measured
here has the same isolation boundary *and* the same configuration:

| Pair | Shared | Different | So the comparison is |
|---|---|---|---|
| Isolyn Wasm vs Extism, fresh instance | In-process Wasm, a fresh instance per call | Wasmtime 48.0.11 vs 50.0.4, WASI command vs plugin ABI, defaults | product-level |
| Isolyn gVisor vs OpenSandbox gVisor, fresh sandbox | runsc `20261207.3`, a fresh sandbox per execution | Static executable as UID 65534 with no network, vs a container image with a shell and agent, root in the container, on a bridge network | product-level; no claim of equal security |
| Isolyn gVisor vs nsjail | Fresh isolation per execution, cgroup v2 | User-space kernel vs the host kernel with no default seccomp | different boundaries |
| Isolyn gVisor vs OpenSandbox runc | Fresh sandbox per execution | Host kernel; an egress sidecar for the network policy | different boundaries |
| Any system's reused instance or sandbox | none | State persists between executions | not isolation-equivalent; Isolyn has no such mode |

**Within each pair**, per the M5 plan's better/comparable/worse labels:

| Pair | Measure | Isolyn is | Qualification |
|---|---|---|---|
| Wasm vs Extism fresh | Median latency, four workloads | better | Direction held in all three sessions; decisive at the round level in 11 of 12 cells, weak for csv-to-json in session 2 (§1.2); magnitude varied up to 9× between sessions, so only the direction is claimed; Wasmtime versions differ |
| | p95 and p99 latency | worse | Echo p95 about 4× higher; csv-to-json and order-router p99 higher; cause not investigated (§1.3) |
| | Compilation in a new process | worse | No persistent cache: 49–113 ms per module against 2.0–2.4 ms (§1.4) |
| | Deadline and memory enforcement | comparable | Both enforced at 50 ms and 64 MiB (§1.5) |
| | Output limit | better | Isolyn caps and flags truncation; Extism has no output limit |
| gVisor vs OpenSandbox gVisor fresh | Latency | better | 5–9× faster in every session (§3.1) |
| | Network | better | Isolyn guests have only loopback; OpenSandbox's gVisor profile cannot apply a network policy and reached the internet (§3.4) |
| | Request strictness | better | Unknown fields and over-ceiling limits rejected; OpenSandbox accepted both |
| | Footprint | better | ≈12.5 MiB against ≈260 MiB resident (§3.5) |
| | Platform features | worse | No interactive sessions, file or process APIs, images or SDKs |
| gVisor vs nsjail | Latency | worse | About 20× slower (§2.1) |
| | Deadline resolution | better | Milliseconds against whole seconds |
| | Output limit | better | nsjail has none |
| | Workload forms | worse | Static AMD64 executables only; nsjail runs any Linux executable |

**Demonstrated strengths**, each limited to the conditions measured:

- **Short-lived fresh gVisor execution.** About 96–120 ms per execution over
  HTTP on 2-vCPU hosted runners, the fastest of the gVisor-based paths
  measured. Across 17 historical matched runs (12 pairs per run), its median
  ranged from 2.7% below to 5.8% above direct runsc through the same
  launcher; statistical equivalence was not established (corrected
  2026-12-15; [BENCHMARKS](benchmarks.md#all-matched-runs-m2-to-m6)).
- **Small operational footprint.** One binary and one configuration file;
  ≈12.5 MiB resident and no measurable idle CPU.
- **Explicit capability and resource enforcement.** Capabilities are denied
  by default; requests cannot relax operator policy; unknown fields,
  conflicting requirements and limits above ceilings are rejected before
  execution; deadline, memory and output limits are enforced per execution
  and verified in the guest's own view on gVisor (§2.2).
- **Output limits and truncation reporting.** The only system measured that
  caps output, and it tells the caller.
- **Embedded and standalone execution.** One crate provides the library
  (`examples/embed.rs`), `isolyn run` and the loopback HTTP service, with the
  same results across all three (M4 conformance suite).
- **Low HTTP integration overhead.** +52.83 µs (persistent connection) and
  +107.91 µs (new connection) on Wasmtime
  ([M4](benchmarks.md#m4-service-overhead)); +1.26 ms and +0.99 ms on a
  ≈75 ms gVisor execution (§4.3).

Isolyn is not faster in general: nsjail and every reused-instance mode were
faster, and its Wasm tails are worse than Extism's. It is not shown to be
more secure than any system here: the boundaries differ, and no independent
security review has been carried out.

**What competitors provide that Isolyn does not:**

| System | Capabilities Isolyn lacks |
|---|---|
| Extism | Reusable plugin instances with state; host functions; a persistent compilation cache; host SDKs and plugin PDKs in many languages; an allow-list for plugin HTTP calls |
| nsjail | Any Linux executable, including dynamically linked ones; about 5 ms per execution; detailed mount, seccomp and namespace configuration; no daemon |
| OpenSandbox | Long-lived interactive sandboxes; file and process APIs; any container image; egress network policy (runc); several runtimes behind one API; SDKs in five languages |

## 5. Systems not compared

**Tier C (microVMs): deferred.** Not executed in M5, by decision of
2026-12-11. microVM execution and performance comparisons move to the
advanced-runtime milestone (preferably M10) on representative hardware: on
GitHub-hosted runners a microVM runs only under nested virtualization
([addendum](../records/m5/M5_C1_TIER_C_ADDENDUM.md), [first KVM probe](../benchmarks/m5-kvm-probe-linux-amd64-48700978340.txt),
[second KVM probe](../benchmarks/m5-kvm-probe-linux-amd64-48702063455.txt)).
The addendum and probe evidence are kept for that milestone.
5. Treat Tier C as a separate decision (addendum).


**Tier D (qualitative only): Microsoft MXC v1.2.0 and Spin v4.3.1.** Read
from source at the pinned references
([MXC `d666552`](https://github.com/microsoft/mxc/tree/d666552e8d88074f337ac522973341221f5f15cb),
[Spin `v4.3.1`](https://github.com/spinframework/spin/tree/v4.3.1)); nothing
was built or run, so nothing here is an observed result.

| | Isolyn | MXC v1.2.0 | Spin v4.3.1 |
|---|---|---|---|
| Workload | Registered WASI p1 module or static AMD64 executable | Any command line | WebAssembly component (Wasmtime 50.0.1) |
| Boundary | In-process Wasmtime, or a fresh gVisor sandbox | Pluggable: Bubblewrap (Linux), Seatbelt (macOS), process containers on Windows, LXC, WSL containers and others | In-process Wasmtime |
| Who sets policy | The operator; requests may only add requirements | The caller, per request (filesystem paths, environment, CIDR network rules); no separate operator ceiling found | The application author, per component in `spin.toml` |
| Network default | None (Wasmtime) or sandbox loopback only (gVisor) | Deny in every direction, CIDR rules only; one backend cannot restrict network | No outbound hosts unless listed (inferred from empty defaults); a disallowed host fails at run time |
| Unknown fields | Rejected | Rejected (`deny_unknown_fields` on the request) | Rejected in the manifest and HTTP trigger configuration |
| Unenforceable policy | Rejected before execution | Rejected by the selected backend before provisioning | Not established |
| Deadline | Per request, ms | `process.timeout`, ms | `--request-timeout` affects WASIp3 only; no default |
| Memory | Per request, within operator ceilings | Only on the WSL container backend | `max_instance_memory` in runtime configuration |
| Output limit | Per request, truncation flagged | No caller limit; fixed caps on some backends | None found; guest output goes to log files |
| Fresh per execution | Always | By default for one-shot requests | Per request for Spin and WASIp2 handlers; WASIp3 handlers are reused by default |
| Integration | Rust library, CLI, loopback HTTP | Rust, .NET and Node SDKs; a JSON executor CLI | CLI and a long-running HTTP server |

Sources at the pinned references:
- MXC:
  [policy contract](https://github.com/microsoft/mxc/blob/d666552e8d88074f337ac522973341221f5f15cb/docs/containment-policy/1.0.0/policy.md),
  [one-shot request type](https://github.com/microsoft/mxc/blob/d666552e8d88074f337ac522973341221f5f15cb/src/mxc-sdk/src/core/mxc_contract/published/v1_0_0/one_shot.rs),
  [Bubblewrap backend](https://github.com/microsoft/mxc/blob/d666552e8d88074f337ac522973341221f5f15cb/docs/backends/bwrap/bubblewrap-backend.md),
  [WSL container limits](https://github.com/microsoft/mxc/blob/d666552e8d88074f337ac522973341221f5f15cb/src/mxc-sdk/src/core/mxc_contract/published/v1_0_0/wslc.rs),
  [README](https://github.com/microsoft/mxc/blob/d666552e8d88074f337ac522973341221f5f15cb/README.md).
- Spin:
  [manifest](https://github.com/spinframework/spin/blob/v4.3.1/crates/manifest/src/schema/v2.rs),
  [component schema](https://github.com/spinframework/spin/blob/v4.3.1/crates/manifest/src/schema/v2/component.rs),
  [HTTP trigger](https://github.com/spinframework/spin/blob/v4.3.1/crates/trigger-http/src/lib.rs),
  [outbound HTTP check](https://github.com/spinframework/spin/blob/v4.3.1/crates/factor-outbound-http/src/spin.rs),
  [memory limit](https://github.com/spinframework/spin/blob/v4.3.1/crates/runtime-config/src/lib.rs),
  [Wasmtime version](https://github.com/spinframework/spin/blob/v4.3.1/Cargo.toml).

Rows marked "inferred" or "not established" were not confirmed in source.

On this reading, MXC is closest to Isolyn's model:
- both reject unknown fields and unenforceable policy;
- both create a fresh sandbox per request by default;
- MXC covers more platforms and backends, and runs arbitrary commands.

Isolyn differs mainly in the operator-ceiling model and in per-request
memory and output limits on every runtime. Spin is an application framework
rather than an execution engine. Strict request parsing is therefore not
unique to Isolyn: it separates Isolyn from the Tier B systems only.
