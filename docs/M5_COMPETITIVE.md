# M5 competitive comparison

Method, pinned versions and limits: [M5_C1_COMPETITORS.md](M5_C1_COMPETITORS.md)
(approved 2026-12-11; §7 governs statistics, lifecycle phases and
verification). Results are grouped by isolation class and never combined into
a single ranking. Every number below comes from hosted GitHub runners; raw
samples are under [benchmarks/](benchmarks/README.md).

Status: Extism complete. nsjail and OpenSandbox pending. Tier C (microVMs)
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

## 2. Fresh sandbox per execution: nsjail 3.6 (pending)

## 3. Container platform: OpenSandbox release-1.3.0, runc and gVisor (pending)
