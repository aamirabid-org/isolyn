# M5 performance, competitive and security engineering plan

Status: revised on December 11, 2026, for review. Decisions D1–D5 are approved in principle. Implementation has not started and waits for approval of this revision.

M5 establishes, with reproducible evidence, what Isolyn does well, where it is comparable, and where alternatives perform better. It also turns the threat model into a traceable verification matrix, puts dependency policy into CI, and carries out the review recommendations that make the evidence maintainable. M5 adds no product features. Arbitrary uploads, remote exposure, authentication, TLS, HTTP/2, new runtimes and native ARM64 support remain out of scope.

Inputs: [hands-on evaluation](../../guide/evaluation-guide.md) · [repository review](REPOSITORY_REVIEW.md) · [competitive analysis](../../architecture/competitive-analysis.md) · [threat model](../../security/threat-model.md) · [benchmark record](../../performance/benchmarks.md)

## Ground rules

- **Measure before optimizing.** M5 records performance and does not tune for benchmark results. A change that would alter a measurement needs a recorded reason other than the number.
- **One evidence standard.** Every result needs pinned versions and digests, runner metadata, the exact configuration, raw samples and a summary script that recomputes the reported figures. Results are stored under `docs/benchmarks/` with the run ID, and indexed in `docs/benchmarks/README.md`.
- **Two kinds of comparison.** Direct runtime overhead compares Isolyn with the same runtime used directly. Product-level comparisons cover other systems. They are reported separately, and a product-level result is never presented as runtime overhead.
- **No cross-class ranking.** In-process Wasm, a user-space kernel (gVisor), Linux namespaces with seccomp, and hardware virtualization are different isolation classes. Within a class Isolyn may be ranked. Across classes, cost is reported next to the boundary it buys.
- **Budget.** The repository is private and runs on the plan's included Actions minutes, which so far this month means 354 Linux and 146 ARM minutes. Standard runners have 2 vCPUs. M5 is capped at 1,500 job-minutes. Remaining allowance is checked before each campaign, and approval is requested before any larger runner, paid service or overrun.

## 1. Comparisons

### 1.1 Direct runtime baselines (mandatory)

Direct Wasmtime 48.0.11 and direct runsc remain the reference for runtime overhead. The existing matched harnesses (`benches/echo.rs` and the runsc benchmark in the native suite) are extended from echo to the [evaluation workloads](../../guide/evaluation-guide.md#3-write-and-build-the-workloads). Those workloads are data transformation, isolated computation and workflow routing. Each is built both as a WASI module and as a static Linux AMD64 executable (R10), so the same logic runs on both runtimes.

### 1.2 Candidate set for product-level comparison

Project state was checked on GitHub on December 11, 2026. It will be checked again before any run.

| Tier | System | Version and license | Isolation class | Why it is relevant | Hosted-runner feasibility |
|---|---|---|---|---|---|
| A | Wasmtime (direct) | 48.0.11, Apache-2.0 | In-process Wasm | Runtime baseline | Running in CI today |
| A | runsc (direct) | 20261207.1 pinned, Apache-2.0 | User-space kernel | Runtime baseline | Running in CI today |
| B | [Extism](https://github.com/extism/extism) | v1.42.0, BSD-3-Clause | In-process Wasm (Wasmtime) | Closest embedded alternative: a library for running untrusted Wasm in applications | Library only. Needs the workloads rebuilt for its plugin ABI. |
| B | [nsjail](https://github.com/google/nsjail) | 3.6, Apache-2.0 | Namespaces, seccomp, cgroups | A common way to run a static executable with limits on Linux, without a user-space kernel | Build from source in the native job. Needs root, as the native job already has. |
| B | [OpenSandbox](https://github.com/opensandbox-group/OpenSandbox) | release-1.3.0, Apache-2.0 | Container, runc by default, gVisor optional | A product-level self-hosted sandbox platform with SDKs. Can be configured with gVisor, the same boundary as the native profile. | Docker on the hosted runner. Its gVisor mode needs verifying first. |
| C | [microsandbox](https://github.com/superradcompany/microsandbox) | v0.8.4, Apache-2.0, beta | microVM (libkrun) | Local-first microVM runtime with a library and SDKs | Needs `/dev/kvm` on the runner. A probe job decides. |
| C | [E2B runtime / Embed](https://github.com/e2b-dev/runtime) | 2026.30, Apache-2.0 | microVM (Firecracker) | The self-hostable core of a widely used agent sandbox | Needs KVM and a multi-service Compose stack. Probe, then judge setup cost. |
| C | [exec-sandbox](https://github.com/dualeai/exec-sandbox) | v1.2.0, Apache-2.0 | microVM (QEMU) | Short-lived execution in a pip-installed library | Needs KVM for useful timings. Optional. |
| D | [Microsoft MXC](https://github.com/microsoft/mxc) | v1.2.0, MIT | Pluggable: process, bubblewrap, microVM | Direct overlap with Isolyn's policy-driven multi-backend model | Qualitative: policy expressiveness, the capability rejection matrix and integration steps. Timings only if a backend matches a class above. |
| D | [Spin](https://github.com/spinframework/spin) | v4.3.1, Apache-2.0 | In-process Wasm (Wasmtime 48, components) | A serverless Wasm framework on the same engine version, with a different programming model | Qualitative, plus an optional HTTP-overhead reference. |

Excluded, with reasons kept in the record:

- **Daytona.** The public repository was archived in June 2026. The last open release, v0.190.0, has an unclear license on GitHub, and development moved private.
- **Hosted services** (E2B Cloud, Modal, Daytona Cloud). They need accounts and payment, and are not reproducible from this repository.
- **Docker with runc alone.** It is covered as OpenSandbox's default configuration, not separately.

Tier B is the mandatory comparison set. Tier C runs only if the KVM probe passes and setup stays within budget. Tier D is qualitative unless an equivalent configuration is found. **Before any competitor infrastructure runs, the exact per-system configuration, workload adaptation and minute estimate will be presented for approval (checkpoint C1).**

### 1.3 Method

| Dimension | Measurement |
|---|---|
| Setup | Steps, commands, privileges and time from a clean runner to the first successful echo. Recorded as a script that CI runs. |
| Integration effort | Lines of code in each system's documented embedding or client path to run the three workloads, with limits and error handling. |
| Latency | Warm and fresh (cold) execution of echo and the three workloads. At least 1,000 samples per path for in-process systems and at least 100 for sandboxed ones. Trial order is rotated between paths. Paired differences are reported where pairing is valid. |
| Throughput | Fixed client concurrency of 1, 2 and 4 on the 2-vCPU runner. The vCPU ceiling is stated with every result. |
| Limits | Whether each limit — deadline, memory, output, CPU, processes — is enforced, configured equivalently, or unavailable. Non-equivalent limits are reported, not hidden. |
| Capability rejection | The same requests to every system: network access, host file access, memory above the limit, a deadline above the limit, and an unknown option. The table records the observed behaviour — rejected, ignored or enforced at run time — not documentation claims. |
| Reproducibility | Each system runs in at least three independent runner sessions. The result reports the median and the min–max range across runs. |

Each result is labelled with an outcome: Isolyn better, comparable, or worse, with the evidence and its isolation class. "Comparable" means the run-to-run ranges overlap.

## 2. Performance verification

All performance work runs on GitHub-hosted runners. Wasmtime work runs in the existing benchmark job on AMD64 and ARM64. Native work runs in the native workflow on AMD64.

| Area | Method | Evidence |
|---|---|---|
| Cold and warm latency | Wasmtime: registration and first-run versus warm runs, for each workload. Native: every execution is a fresh sandbox, so cold is the only mode, and that is stated. | Raw CSV with percentiles, per workload |
| HTTP overhead | Library versus persistent versus fresh HTTP for the realistic workloads, as well as echo, on Wasmtime | Extends the M4 service benchmark |
| Native service overhead | The same three-path benchmark on the native worker: in-process engine, persistent HTTP and fresh HTTP. 120 rotated trials per path. | Closes the M4 limitation |
| Native concurrent throughput | One and two native workers at concurrency 1, 2 and 4, against direct runsc launches with the same cgroup limits | Closes the M3/M4 limitation, constrained to 2 vCPUs |
| Admission contention | Open-loop load at offered rates below, at and above capacity. Records the `admission_us` distribution, the `queue_full` rate and admission timeouts. `/v1/health` is sampled to check that in-flight plus queued never exceeds the bound. | Raw samples, plus a check that fails on a bound violation |
| Mixed runtime | Workloads with both variants under the `gvisor,wasmtime` and `wasmtime,gvisor` priorities, plus explicit runtime requests, under mixed load | Per-runtime worker isolation and the global limit hold. Decisions match policy. |
| Sustained execution | 30-minute Wasmtime service soak and 15-minute native soak at a fixed rate below capacity | RSS, open file descriptors, threads and CPU time sampled every 10 seconds |
| Leaks and cleanup | After warm-up, the RSS trend and the file-descriptor and thread counts must return to baseline. Native soaks also snapshot cgroups, mounts, scratch directories and processes before and after. | The existing native lifecycle diagnostics, extended to the soak |
| Cancellation under load | Seeded random cancellation and client disconnects during load. Capacity, quarantine and outcome consistency are checked afterwards. | Seed recorded with the result |
| Whole-service cost | Service CPU-seconds per 1,000 executions and peak RSS. On the native worker, also the supervisor's cgroup usage. This quantifies the trusted supervisor cost outside workload limits. | Feeds operator sizing guidance |
| Regression detection | Each CI benchmark run compares its median paired overhead with the recorded baseline for the same runner type. A difference over 25% gets a CI annotation, and over 100% fails the job. The thresholds are fixed now, because hosted-runner noise makes tight gates flaky. | Baselines kept in `docs/benchmarks/` |

## 3. Security engineering

### 3.1 Verification matrix

`docs/SECURITY_VERIFICATION.md` will carry one row for every threat in the threat model, including the M3 managed-execution and M4 local-service threats. Each row lists:

- Controls.
- Implementing code, by file.
- Verifying tests, by exact name.
- Evidence: CI runs and logs.
- Known gaps.
- Residual risk.

A CI check (`scripts/check-security-matrix.py`, standard library only) lists the tests with `cargo test -- --list` and with the ignored native lists. It fails if the matrix names a test that does not exist, or if a threat row has neither a test nor an accepted limitation.

### 3.2 Review areas and planned verification

| Area | Review question | Planned tests or analysis |
|---|---|---|
| Artifact integrity and registration | Can the bytes that are verified differ from the bytes that are prepared? Are size and count bounds enforced before allocation? | Trace the read, digest and prepare path in `config.rs` and both executors. Add a test that swaps the file after `check` but before `serve`. |
| Runtime selection and policy | Can any request field relax operator policy or bypass ceilings? | Randomized requests checked against a reference predicate for the decision |
| Configuration and request parsing | Do malformed or hostile inputs cause a panic, unbounded allocation or the wrong error code? | Seeded randomized TOML and JSON inputs, plus a byte-level mutator over valid documents |
| HTTP attack surface | How does hyper handle request smuggling, header limits, slow writers and half-closes? | Raw-socket tests: conflicting `Content-Length`, `Content-Length` with `Transfer-Encoding`, invalid chunk sizes, header-count limits, byte-at-a-time writes |
| Local API exposure | `Host` handling for IPv6 loopback and `localhost`, and refusal of every non-loopback listener | Extend the existing exposure tests to `[::1]` listeners |
| Resource exhaustion | Connection, body, header and queue bounds under combined load | Combined slow-client and saturation test, with health sampled throughout |
| Admission and cancellation races | Cancellation at every state: queued, admitted, running and completing | Seeded stress with cancellation at random offsets. Capacity and outcomes are checked after every run. |
| Native launcher privileges | Inherited file descriptors, environment and capabilities into runsc, and the root requirement | Read `/proc/<pid>/fd`, `environ` and `status` of runsc from the native suite. Document which privileges are still required. |
| Filesystem and network isolation | Scratch exhaustion, `/proc` exposure, signals and `ptrace` against siblings | New native fixtures. Wasmtime: deep recursion, large tables and many functions at registration. |
| Quarantine and cleanup | Is every cleanup failure path covered? | Extend fault injection to each cleanup step the launcher performs |
| Supply chain | Advisories, licenses, sources and duplicates in both builds. runsc and action pinning. | `deny.toml`, the deny and audit job, and a review of `20261207.3` |

### 3.3 Pipelined-client disconnects

Finding: in hyper 1.13.1, an in-flight request checks for end-of-file only while its read buffer is empty (`mid_message_detect_eof` in `proto/h1/conn.rs`). Once a client has sent bytes after the current request, which is what pipelining does, the server stops watching for end-of-file until the response is written. A pipelining client that disconnects therefore leaves its execution running to completion or its deadline.

There are three options:

- **Disable keep-alive.** This closes the read side, so normal disconnect detection would stop working too. Rejected.
- **Watch the socket independently.** Duplicate its descriptor and wait for `POLLRDHUP` in a task. This works on Linux, but adds unsafe descriptor handling and platform-specific code.
- **Document the limitation.** The cost is bounded: the execution holds capacity no longer than its deadline, at most the operator's timeout ceiling. A pipelining client gains nothing over one that simply waits. Common clients (curl, Python `urllib`, Node.js `fetch`) do not pipeline. Callers are trusted local processes.

Recommendation: keep it as a documented experimental-release limitation. Add a test that pins the behaviour: a pipelined request runs to its deadline, capacity returns, and nothing leaks. Revisit the descriptor watcher after v0.1.0 if remote or untrusted callers come into scope.

### 3.4 Dependency policy

- `deny.toml` covers four checks:
  - Advisories: deny, with an empty ignore list.
  - Licenses: an explicit allow list taken from the current inventory, with exceptions named.
  - Bans: duplicate versions reported, wildcard versions denied.
  - Sources: crates.io only.
- A `deps.yml` workflow runs a pinned `cargo-deny` and a pinned `cargo-audit` in a container. Both are installed with `cargo install --locked --version`. Each run records the advisory-database commit.
- The workflow runs on dependency changes and weekly (D4), and the checks are the same for the default and `cli` builds.
- An advisory found is either fixed or recorded with its reachability analysis. It is never silenced to pass.

### 3.5 Randomized testing

The generators use a small seeded PRNG in the test support module, so no dependency is added. CI runs a fixed seed list plus one seed derived from the run ID, printed in the log. Any failing seed is stored as a regression case under `tests/regressions/` and replayed in every run. No nightly Rust and no coverage-guided fuzzing (D3).

## 4. Maintainability and developer experience

These are the review recommendations scheduled for M5. Each is a small, separately tested change.

| ID | Change |
|---|---|
| R4 | Reject configured ceilings above the runtime profile maximum, naming the runtime and the value. |
| R5 | Add shared result accessors on `CompletedExecution`, and use them in `wire.rs`. |
| R6 | Replace `wasmtime::Error` in the public `Execution` with an Isolyn error type. This is a breaking change before v0.1.0; see D6. |
| R7 | Add `isolyn::sha256`. Name the limit and maximum in `invalid_limits`, and report the exhausted resource where the backend knows it. JSON fields are additive, with a schema update. |
| R8 | Skip the full CI run on documentation-only pushes, keeping `docs/api/**` covered. |
| R9 | Split `tests/interfaces.rs` into a directory module. |
| R10 | Add `examples/embed.rs` and `examples/workloads/`, with WASI and static native builds, built in CI. |
| R11 | Untrack `.DS_Store`, extend `.gitignore`, and add `docs/README.md` and `docs/benchmarks/README.md`. |

## 5. Limitations and release classification

| Limitation | Classification | Justification and M5 action |
|---|---|---|
| Native ARM64 unverified | Experimental-release limitation | The native profile is documented as AMD64 only, and the code rejects other ELF machines. Support is post-v0.1.0. |
| Native concurrent throughput unmeasured | Release blocker for any native performance claim | Measured in M5 (§2). The release states the 2-vCPU constraint. |
| Native service overhead unmeasured | Release blocker for any native performance claim | Measured in M5 (§2). |
| No resource accounting across engine instances | Experimental-release limitation | Documented as one engine per host or worker. Cross-instance accounting is post-v0.1.0. |
| Trusted supervisor costs outside workload cgroups | Experimental-release limitation | M5 measures supervisor and service cost (§2), so operators can size hosts. Enforcing it is post-v0.1.0. |
| Native cross-interface conformance narrower than Wasmtime's | Release blocker | M5 runs the shared conformance table on the native worker for every case that applies to gVisor. |
| Pipelined-client disconnect detection | Experimental-release limitation | Bounded by the deadline. Pinned by a test (§3.3). |
| No authentication, TLS or HTTP/2 | Post-v0.1.0 enhancement | Loopback-only trusted callers is the release scope. |
| Production security not independently established | Experimental-release limitation | The release states it is not for hostile multi-tenant production use. An independent review is a prerequisite for any production claim. |
| Competitive superiority not established | Experimental-release limitation | Release material may claim only measured M5 results, with their isolation class and conditions. |

Additional release risks identified in this review:

- A stale security policy (R1).
- Crate packaging contents (R2).
- Wasmtime types in the public API (R6).
- Package and trademark clearance, still pending per the README.
- The patch cadence of pinned runsc and Wasmtime.
- A single maintainer.

## 6. Acceptance criteria

### Mandatory

| Area | Criterion |
|---|---|
| Competitive comparison | Every Tier B system has been run, with its configuration approved at C1. Tier C and D systems are run or recorded as not compared, with the reason. Each result has raw data, a reproduction script, runner metadata and a better/comparable/worse label within its isolation class. Results are reported across at least three runner sessions. |
| Reproducibility | Every published figure is regenerated by a checked-in script from checked-in raw data, and `docs/benchmarks/README.md` indexes every file. |
| Regression detection | The CI benchmark compares against recorded baselines with the §2 thresholds, and has demonstrated both an annotation and a failure on an injected slowdown in a throwaway branch. |
| Sustained execution | 30-minute Wasmtime and 15-minute native soaks finish with zero failed executions at the offered rate. After warm-up, RSS growth is below 5%, and file-descriptor and thread counts return to baseline. |
| Native concurrency and overhead | Native concurrent throughput and native service overhead are recorded at the stated concurrency levels, with direct-runsc comparison and the vCPU constraint. |
| Cleanup and recovery | After every soak, cancellation stress and fault-injection run: no leaked cgroups, mounts, scratch directories, processes or file descriptors, quarantine reported exactly for injected faults, and capacity restored. |
| Dependency policy | `cargo-deny` and `cargo-audit` pass on both builds in CI, with no unresolved advisory. The license inventory and the runsc review are recorded. |
| Threat coverage | Every threat row has a named passing test or an accepted, documented limitation. The matrix check runs in CI. New tests pass on Linux AMD64, on ARM64 for Wasmtime, and on the native worker. |
| Randomized tests | Seeded generators cover configuration, request and HTTP parsing and admission races. Seeds are recorded, and any failing seed has a regression case. |
| Native conformance | The shared conformance table passes on the native worker for every applicable case. |
| Maintainability | R4–R11 are done, each with tests, and no public interface or evidence link is broken. |
| Developer experience | The evaluation guide's examples live in `examples/` and are built in CI. The guide is rerun against the M5 revision. |
| Documentation accuracy | README, API, contract, threat model, benchmark record and roadmap match the implementation. Every claim links to evidence. |

### Optional

- Tier C microVM comparisons, if the KVM probe passes.
- The pipelined-disconnect socket watcher prototype, measured but not merged.
- R14, preparing one worker per runtime for `isolyn run`, if measurement shows it matters.
- An ARM64 hosted run of the Wasmtime soak.

## 7. Sequence

1. Hygiene, the evidence index, CI path filters and the `tests/interfaces` split (R8, R9, R11).
2. Dependency policy: `deny.toml`, the deps workflow and the review (§3.4).
3. The security matrix and its CI check, then the new negative and randomized tests (§3).
4. API and configuration corrections (R4–R7) and examples (R10).
5. The performance program on Isolyn and the direct baselines (§2).
6. Checkpoint C1: present competitor configurations and the minute estimate. After approval, run Tier B, then the KVM probe and Tier C if feasible, then Tier D.
7. Acceptance record and closure.

Each slice is committed and verified separately. The native workflow is dispatched for slices that touch native code or evidence.

## Decisions

| ID | Decision | Status or recommendation |
|---|---|---|
| D1 | Comparison set | Approved in principle. Tiers A–D above, with the exclusions listed. The final configurations come at checkpoint C1. |
| D2 | Dependency tooling | Approved in principle. Pinned `cargo-deny` plus `cargo-audit`, in CI only. |
| D3 | Fuzzing | Approved in principle. Seeded randomized tests on stable Rust only. |
| D4 | Scheduled runs | Approved in principle. A weekly dependency job only. |
| D5 | Native concurrent throughput | Approved in principle. Measured in M5. |
| D6 | Breaking API change R6, plus optionally R16, before v0.1.0 | Recommend R6. R16 is optional and should ship with R6 or not at all. Needs approval. |
| D7 | M5 Actions budget of 1,500 job-minutes on standard runners | Needs approval. Larger runners or paid services need a separate request. |
| D8 | Regression thresholds of 25% (annotation) and 100% (failure) | Recommend. Revisit after three baseline runs. |

[Roadmap](../../project/roadmap.md) · [Release checklist](../../project/release-checklist.md) · [M4 plan](../m4/M4_PLAN.md)
