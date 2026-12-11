# M5 checkpoint C1: competitor comparison proposal

Status: **approved 2026-12-11** (Tier B and the KVM probe, ≈206 x64
job-minutes inside the M5 cap). §7 records the methodological refinements
required by the approval; where §7 and an earlier section differ, §7
governs. Tier C stays outside this approval. This page fixes the systems, versions, configurations, workloads, method and
Actions estimate for the competitive part of M5 (plan §1.2–1.3). Project
state was rechecked through the GitHub API on 2026-12-11; no candidate is
archived and every latest release matches the plan.

## 1. Systems and pinned references

| Tier | System | Release | Commit | License | Isolation class |
|---|---|---|---|---|---|
| B | [Extism](https://github.com/extism/extism) | v1.42.0 (crate `extism` 1.42.0, plugins `extism-pdk` 1.4.1) | `1a5bde176874640d111e4047baa8087438a1917e` | BSD-3-Clause | In-process Wasm on Wasmtime **50.0.4** |
| B | [nsjail](https://github.com/google/nsjail) | 3.6 | `f78475530b46d0186111a9096b30725f816b55fe` | Apache-2.0 | Linux namespaces, seccomp-bpf, cgroup v2; shares the host kernel |
| B | [OpenSandbox](https://github.com/opensandbox-group/OpenSandbox) | release-1.3.0 (server `opensandbox-server` 1.3.0) | `8408f65fbee36f6ffc04f04569ecb8cb3164983f` | Apache-2.0 | Docker container: runc (default) and gVisor runsc (`[secure_runtime] type = "gvisor"`) |
| C | [microsandbox](https://github.com/superradcompany/microsandbox) | v0.8.4 (beta) | `1acfc55e7f4b2cb02d96c96694b0dc785b50392e` | Apache-2.0 | microVM (libkrun) |
| C | [E2B runtime](https://github.com/e2b-dev/runtime) | 2026.30 | `f32ee8a2a50052f32e3632ceb451111a98dd5104` | Apache-2.0 | microVM (Firecracker) |
| C | [exec-sandbox](https://github.com/dualeai/exec-sandbox) | v1.2.0 | `413310ad0d03c233a1ab68ab8418a5e301729112` | Apache-2.0 | microVM (QEMU) |
| D | [Microsoft MXC](https://github.com/microsoft/mxc) | v1.2.0 | `d666552e8d88074f337ac522973341221f5f15cb` | MIT | Pluggable; qualitative only |
| D | [Spin](https://github.com/spinframework/spin) | v4.3.1 | tag `v4.3.1` | Apache-2.0 | In-process Wasm components; qualitative only |

Every source is fetched at the commit above and its checksum recorded, the
same way the runsc release is pinned today.

**Approval requested now: Tier B and the one-minute KVM probe.** Tier C is
proposed only as far as the probe: if `/dev/kvm` is usable on the hosted
runner, a separate C1 addendum with the same detail will follow before any
Tier C system is installed. Tier D stays qualitative (a written comparison of
policy model, capability rejection and integration steps from documentation
and source, with no execution).

## 2. Workloads and adaptation

The same four workloads run everywhere: echo and the three evaluation
workloads (`csv-to-json`, `primes`, `order-router`). The logic is not changed
per system; only the entry point is adapted.

| System | Artifact | Adaptation |
|---|---|---|
| Isolyn (Wasmtime) | WASI command modules, as today | none |
| Isolyn (gVisor) | static non-PIE musl executables (R10), as today | none |
| Extism | Extism plugins for `wasm32-unknown-unknown` | Each workload's logic moves into a function in a small shared module. The existing WASI binaries call it from `main`; a plugin crate under `benches/competitors/` calls it from an `extism-pdk` export. Plugins read input with the PDK, not stdin. |
| nsjail | the same static executables as Isolyn's gVisor profile | none |
| OpenSandbox | the same static executables in a local image built on the runner (`busybox:musl` base, nothing pushed) | Its command API has no stdin, so each input is uploaded as a file and run as `sh -c '/workload < /tmp/input'`. The shell in the image is required for that redirect. |

The competitor harness code lives under `benches/competitors/` with its own
lock files, outside the Isolyn crate. No competitor becomes an Isolyn
dependency.

## 3. Configuration and limits

Target limits match Isolyn's evaluation configuration: 2 s deadline (50 ms
for the deadline case), 64 MiB memory, 64 KiB output, no network, no host
files.

| Limit | Isolyn | Extism | nsjail | OpenSandbox |
|---|---|---|---|---|
| Deadline | per request, ms | `Manifest::with_timeout`, ms | `--time_limit`, **whole seconds** only; sub-second deadlines are **not equivalent** and are enforced by the harness killing the process, reported as such | `timeout` on the command, ms |
| Memory | Wasm: store limit; gVisor: cgroup | `with_memory_max` in 64 KiB pages | `--use_cgroupv2 --cgroup_mem_max 67108864` | `resourceLimits.memory: 64Mi` |
| Output | capped, truncation flagged | **no cap**: harness measures, reported as not enforced | **no cap** (pipe) | **no cap** (event stream) |
| CPU | gVisor: 1 CPU cgroup quota | none (single thread) | `--cgroup_cpu_ms_per_sec 1000` | `resourceLimits.cpu: "1"` |
| Processes | gVisor: pids cgroup | n/a | `--cgroup_pids_max 32` | engine default |
| Network | denied / sandbox loopback | no WASI sockets | new empty network namespace (default) | the server reaches `execd` over Docker networking, so the container keeps an interface; outbound traffic is denied with a deny-all `networkPolicy` (egress sidecar). **Not equivalent** to an empty namespace; what a guest can reach is tested at setup and reported |
| Host files | denied | no preopened directories | `--chroot` to an empty read-only directory holding only the executable | image filesystem only, no volumes |
| Identity | non-root guest UID | n/a | `--user 65534 --group 65534` | image default user, recorded |

Each system is run as its documentation describes for this use, with
privileges noted: Extism unprivileged; nsjail and OpenSandbox need root
(nsjail for namespaces and cgroups; OpenSandbox for Docker, and for gVisor it
registers `runsc` as a Docker runtime in `/etc/docker/daemon.json` on the
disposable runner and restarts Docker). Nothing is changed on the macOS host.

## 4. Method

As in plan §1.3, with these specifics:

- **Paths.** In-process (Isolyn library vs Extism, both warm and with a fresh
  instance per call); fresh sandbox per execution (Isolyn gVisor vs nsjail vs
  OpenSandbox-runc vs OpenSandbox-gVisor). OpenSandbox is also measured with
  one long-lived sandbox reused for many commands, its normal model; that path
  is labelled as **not isolation-equivalent** to a fresh sandbox.
- **Samples.** ≥1,000 per path in-process, ≥100 per path sandboxed, per
  workload. Trial order rotated between paths. Paired differences only where
  the same input and trial index are used back to back.
- **Throughput.** Client concurrency 1, 2 and 4 on the 2-vCPU runner, with
  the vCPU ceiling stated.
- **Capability rejection.** The same five requests to every system — network
  access, host file access, memory above the limit, deadline above the limit,
  unknown option — recorded as rejected, ignored or enforced at run time, from
  observation only.
- **Setup and integration.** Each system's setup is a CI script; time from a
  clean runner to the first echo is recorded, and the lines of harness code
  per system are counted.
- **Reproducibility.** Three independent runner sessions per system. The
  statistics reported are set in §7.1; overlapping min–max ranges alone are
  not used to call two results comparable.
- **Evidence.** Raw CSVs, environment and logs under `docs/benchmarks/` with
  run IDs, as for every other result.

## 5. Actions estimate

| Job | Runner | Per session | Sessions | Minutes |
|---|---|---|---|---|
| KVM probe | ubuntu-24.04 | 1 | 1 | 1 |
| Extism vs Isolyn library | ubuntu-24.04 | 10 | 3 | 30 |
| nsjail vs Isolyn gVisor (native job, root) | ubuntu-24.04 | 15 | 3 | 45 |
| OpenSandbox runc and gVisor vs Isolyn gVisor | ubuntu-24.04 | 30 | 3 | 90 |
| Allowance for one failed setup per system | | | | 40 |
| **Total requested** | | | | **≈206** |

All x64 job-minutes on standard hosted runners, inside the 1,500-minute M5
cap and the included allowance; the Actions budget stays at $0 with usage
blocked rather than billed. The ledger is updated after every session.

## 6. Limitations stated in advance

- Isolation classes differ. Only Isolyn-gVisor and OpenSandbox-gVisor share a
  boundary; nsjail shares the host kernel; Extism and Isolyn-Wasmtime share a
  boundary class but not an engine version (50.0.4 vs 48.0.11). Results are
  reported per class and never as a single ranking.
- OpenSandbox is a platform with a control plane (server, Docker, `execd`);
  its per-execution cost includes that design, which favours long-lived
  sandboxes. The comparison reports this rather than adjusting for it.
- nsjail's one-second deadline granularity and the missing output caps in
  three systems are reported as non-equivalent limits.
- Hosted runners vary in CPU model between sessions; each session records it,
  and cross-session ranges include that variation.
- No system is tuned beyond its documented configuration. Where a better
  configuration is found during setup, it is recorded and used for all
  sessions of that system, not mixed.

## 7. Refinements required by the approval

### 7.1 Statistics

For every path and workload: sample count, median, p95 and p99 per session;
cross-session variability (the median of each session and their spread);
and a 95% bootstrap confidence interval for the median (10,000 resamples,
fixed seed, recorded). Where two paths run interleaved on the same runner with
the same input and trial index, the paired per-trial difference is reported
with its own median and interval. A difference whose interval includes zero,
or whose direction changes between sessions, is reported as
**inconclusive** rather than as a ranking. Every raw sample is kept.

### 7.2 Runtime versions

Extism v1.42.0 embeds Wasmtime 50.0.4; Isolyn uses Wasmtime 48.0.11. The
Extism result is therefore a product-level comparison (engine version,
wrapper, host-function ABI and defaults together), not a measurement of
wrapper overhead. Isolyn is not upgraded to align versions.

### 7.3 Lifecycle phases

Where a system exposes the boundary, each execution is split into sandbox
creation, artifact preparation, input transfer, command execution, output
retrieval and cleanup. For OpenSandbox these are separate API calls and are
timed separately; fresh-sandbox and reused-sandbox runs are reported in
separate tables, and the reused path is never presented as
isolation-equivalent to a fresh sandbox. Isolyn's own split is the existing
lifecycle diagnostics (prepare, create, start, wait, delete). Phases a system
does not expose are marked as not separable rather than estimated.

### 7.4 Enforcement verified, not configured

Each sandboxed system runs a verification step before timing, using the
static probe already used for Isolyn's native tests (guest identity,
capabilities, `NoNewPrivs`, visible processes and mounts, environment
variable names) plus:

- memory: a guest that allocates past 64 MiB, recording whether it is
  killed, gets an allocation failure or succeeds, and which accounting
  boundary (cgroup, container, Wasm store) applied;
- network: attempts to reach the runner's public address, the Docker bridge
  gateway and an external address, recording each outcome;
- deadline: a spinning guest, recording the observed end time against the
  requested deadline and who enforced it (product or harness);
- cleanup: processes, cgroups, containers and mounts left after each phase.

Where a system has no output cap, the harness reads at most 1 MiB and then
kills the execution; this is reported as a **harness protection, not a
product capability**. Container images are pinned by digest (`busybox:musl`,
and any image OpenSandbox pulls), and Docker, containerd, runc and runsc
versions are recorded.

Privileged infrastructure runs only on disposable hosted runners. The
competitor workflow has `permissions: contents: read`, uses no secrets, and
binds every service to `127.0.0.1`; nothing is exposed publicly.

### 7.5 Operational record

Per system, alongside performance: installation and setup time from a clean
runner, time to first successful execution, required services and
infrastructure, configuration size (files and lines), privileges required,
lines of harness integration code, and idle CPU and RSS of the system's
long-lived processes over 60 s where it has any. Each system is described
against its intended architecture and use case.

### 7.6 Neutrality and blockers

Strengths and weaknesses of every system, Isolyn included, are reported with
the same standard of evidence; no unfavourable result is omitted. Sharing a
runtime is not treated as sharing a security guarantee. If a comparison cannot
be run fairly or reproducibly, the blocker is recorded instead of a number.

### 7.7 Scope

Tier C needs a separate addendum (configurations, expected value, Actions
estimate) even if the KVM probe succeeds. Tier D stays qualitative. The
Actions ledger is updated after each session and no charges are incurred.
