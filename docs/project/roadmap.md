# Roadmap

<!-- description: Isolyn's milestones, what each one delivered, and the deferred engineering items in priority order. Planned items are not available until released. -->

One permanent codebase. Benchmark and test as features land. Dates are estimates, not commitments.

| Milestone | Scope | Exit condition |
|---|---|---|
| M0 / week 1 | Foundation | Owner reviews docs, name and license; toolchain and Linux test host identified |
| M1 / weeks 2-3 | Wasmtime engine | Complete. Registered WASI execution and its deadline, memory, output and capability checks passed on Linux AMD64 and ARM64. |
| M2 / weeks 4-5 | Runtime abstraction and gVisor | Complete. Both runtime profiles passed their scoped verification and matched benchmark checks. |
| M3 / weeks 6-7 | Policy and admission | Complete. Fail-closed selection, bounded admission, cancellation and cleanup accounting passed with both runtime profiles, including native CPU, PID and concurrency enforcement. [Implementation plan](../records/m3/M3_PLAN.md) |
| M4 / weeks 8-9 | CLI and local API | Complete. The library, CLI and loopback HTTP API passed shared conformance and negative-path tests with both runtime profiles, and the service overhead was measured. [Implementation plan](../records/m4/M4_PLAN.md) |
| M5 / weeks 10-11 | Competitive engineering | Complete; accepted on 2026-12-11. [Acceptance record](#m5-acceptance) · [Plan](../records/m5/M5_PLAN.md) · [Competitive comparison](../performance/m5-competitive.md) · [Security matrix](../security/security-verification.md) |
| M6 / week 12 | Experimental v0.1.0 | Complete; closed on 2026-12-12. 0.1.0 is published on GitHub (pre-release) and crates.io from release revision `e58625d`. [Acceptance report](../records/m6/M6_ACCEPTANCE.md) · [Plan](../records/m6/M6_PLAN.md) · [Release checklist](release-checklist.md) |
| M7 | Public launch and adoption | L3, L2, the pre-launch content review and L4 closed; L5 open. The [plan](../records/m7/M7_PLAN.md) was approved and L0 authorized on 2026-12-12. Priority 0 ([CI governance](../records/m7/M7_CI_GOVERNANCE.md)) and L1, the documentation reorganisation ([acceptance and pause record](../records/m7/M7_L1_ACCEPTANCE.md)), closed on 2026-12-12. L3, integration examples and developer documentation, was authorized on 2026-12-14, merged on 2026-12-14 and verified natively the same day ([L3 acceptance](../records/m7/M7_L3_ACCEPTANCE.md)); the owner accepted it on 2026-12-14 (UTC) and authorized L2, the website and the move of the documentation under `/docs/`, for implementation and pre-deployment verification ([L2 acceptance](../records/m7/M7_L2_ACCEPTANCE.md)). L2 was merged and deployed to `https://isolyn.dev/` on 2026-12-15 (UTC), under the owner's deployment authorization, and verified live; the owner gave L2 final acceptance on 2026-12-15 (UTC). The pre-launch content review, covering corrections, the README, website copy and search metadata, was accepted, merged and deployed on 2026-12-15 (UTC) ([record](../records/m7/M7_PRELAUNCH_CONTENT.md)). L4 planning began on 2026-12-15 (UTC). Its first step, G-R0, corrected the matched runsc benchmark evidence to all 17 completed runs; it was merged, deployed and closed the same day ([record, §10 and §11](../records/m7/M7_PRELAUNCH_CONTENT.md#11-g-r0-merge-deployment-and-closure-2026-12-15)). The public launch ran from 2026-12-15 and L4 closed on 2026-12-22 ([L4 acceptance](../records/m7/M7_L4_ACCEPTANCE.md)). L5, the evaluation period, runs to 2027-01-14 ([adoption record](../records/m7/ADOPTION.md)). M8 is not authorized. |

## After v0.1.0

Deferred engineering items, in priority order. Each needs owner approval before work starts.

| Priority | Item | Why | Required verification |
|---|---|---|---|
| P1 | Replace the per-execution Wasmtime deadline thread with one persistent timer thread per executor, disarmed synchronously before each execution returns | Spawning and joining the thread is about 40% of the median echo latency and part of the tail (local measurement; [M6 plan §1.1a](../records/m6/M6_PLAN.md#11a-carried-over-engineering-items)). Deferred at G1: the verified deadline mechanism is not changed during M6. | The deadline, cancellation and adversarial suites; new tests showing a stale deadline cannot interrupt the next execution; concurrency and soak regression; a hosted benchmark before and after |
| P2 | A persistent compilation cache | Every new process recompiles each module, at 49–113 ms per module on hosted runners ([M5 §1.4](../performance/m5-competitive.md#14-setup-and-compilation)) | Cache integrity checked against the artifact digest; benchmarks |
| Unranked | macOS binaries | Deferred at G1, together with paid Apple signing | A macOS CI job within budget |

## First implementation slice

Check Rust and Cargo availability. Initialize a single library crate with a CLI only if needed for a runnable example. Pin a compatible Wasmtime release. Implement a registered local WASI fixture that reads stdin and writes stdout. Add tests for success, malformed artifact, bounded output and denied capabilities; add deadline and memory tests before expanding the interface. Run fmt, clippy and tests. Record actual results. Do not add gVisor, HTTP or SDK scaffolding until the first slice works.

## M1 verification

| Status | Requirement |
|---|---|
| Complete locally | Artifact registration and request bounds, memory admission, output capture, trap handling, cancellation signaling, cleanup and concurrent executor separation. Stable Rust 1.100.1 on arm64 macOS passed formatting, Clippy, compilation and 13 tests. |
| Complete locally | Matched direct Wasmtime echo measurements for warm and cold execution, compilation, registration and concurrent throughput. Raw samples and reproduction commands are in the [benchmark record](../performance/benchmarks.md). |
| Complete locally | WASI host-call, resource-boundary, dependency advisory and license metadata reviews. See the [M1 security review](../security/m1-security.md). |
| Verified on Linux AMD64 | Formatting, Clippy, compilation and all 13 standard tests passed. All four gated adversarial tests passed in the separate container job. [Standard job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968460), [adversarial job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968210) |
| Verified on Linux ARM64 | Formatting, Clippy, compilation and all 13 standard tests passed. All four gated adversarial tests passed in the separate container job. [Standard job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968686), [adversarial job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968402) |
| Verified on Linux AMD64 | The matched echo benchmark passed. Its 978 raw measurements reproduce the CI summary. Raw samples, runner metadata and limits on interpretation are in the [benchmark record](../performance/benchmarks.md#matched-linux-echo-baseline). |

M1 was approved for closure on December 10, 2026. All five jobs passed in [GitHub Actions run 48619052300](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300) for implementation commit `9f79b61`. The adversarial suite verified guest epoch interruption, active cancellation with a concurrent peer, memory growth limits and capability denials. The in-process backend still has no hard host RSS or native-code deadline guarantee.

## M2 first checkpoint

The runtime checkpoint was approved and pushed as `ba05a81`. All five jobs passed in [GitHub Actions run 48623367863](https://github.com/aamirabid-org/isolyn/actions/runs/48623367863). The standard suite passed 15 tests on each of Linux AMD64 and ARM64, and the separate adversarial jobs passed all four gated tests on each architecture.

The matched Wasmtime comparison was repeated against M1 on the development host and on Linux AMD64. The [benchmark record](../performance/benchmarks.md#m2-runtime-checkpoint-linux) links both sets of samples and explains the timing differences. No reproducible abstraction regression was established in these comparisons.

## M2 acceptance

M2 closed on December 11, 2026. This closure covers the Wasmtime profile on Linux AMD64 and ARM64 and the pinned native gVisor systrap profile on dedicated Linux AMD64. The initial native failures and their fixes are preserved alongside the passing runs. [Native verification record](../reference/gvisor.md#native-verification) · [Threat model](../security/threat-model.md#verified-m2-boundaries)

| Criterion | Verified evidence |
|---|---|
| Runtime abstraction and existing Wasmtime behavior | The approved checkpoint preserved the blocking API and introduced typed prepared artifacts, exact capability matching and structured results. Final CI passed 21 AMD64 and 22 ARM64 standard tests, plus four gated Wasmtime tests on each architecture. [Final Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48649786267) |
| Immutable native artifacts and fail-closed launcher | Digest and static ELF validation, fixed OCI bundles, pinned runsc integrity, operator-only configuration, unsupported requirements rejected and no host fallback. [Native contract](../reference/gvisor.md) |
| Native workload, limits and isolation | All five native tests passed. The suite covered host file access, outbound TCP attempts to worker-reachable loopback and non-loopback endpoints, guest deadline and cancellation, output bounds, cgroup OOM and WASI/native conformance. CPU, PID, memory and swap settings were checked by readback. [Final native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408) |
| Cleanup and failure handling | Eighteen repeated fast exits preserved status and both streams. The signal, cancellation, deadline and OOM paths passed. The acceptance log shows 29 empty workload cgroups before deletion, absent cgroups after deletion, and no pinned scratch namespace mounts. Failed cleanup still quarantines the executor. [Acceptance log](../benchmarks/m2-native-linux-amd64-48650505408-verification.log) |
| Matched benchmarks and engineering checks | Two native runs produced 12 fresh-sandbox pairs each. The raw data reproduce both CI medians and support the reported tails and signed deltas. Final Wasmtime CI produced 978 samples. Formatting, Clippy, build and 22 local standard tests passed on macOS ARM64. [Benchmark record](../performance/benchmarks.md#matched-native-runsc-baseline) |

Native ARM64, CPU and PID saturation, and concurrent native throughput remain unmeasured. M3 owns policy selection and shared admission. The native workload resource cap excludes trusted supervisor costs, and the verified profile requires a dedicated root worker. Production hostile multi-tenant use still requires independent security review.


## M3 implementation

The managed engine now binds immutable prepared variants, explains deterministic selection, and admits work through a bounded queue and worker pool. Operator and caller guarantees apply before selection. A request keeps its selected runtime and submission deadline while waiting. A cleanup failure retires the worker and retains its capacity charge.

| Verification | Status |
|---|---|
| Local selection and admission | Covers capability rejection, explicit preferences, immutable digest binding, queue saturation, expiry and cancellation, successful wake-up and quarantine accounting. |
| Hosted regression | Passed 25 standard Linux AMD64 tests, 26 on ARM64, and all five gated Wasmtime tests on each. All six gated native AMD64 tests passed. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48664177819) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481) |
| Native CPU and PID enforcement | Under about three CPUs of demand, the workload stayed at its one-CPU quota and all 10 periods in a one-second window were throttled. Host forks stopped at the 128-task cap with `EAGAIN`. [Acceptance record](../reference/gvisor.md#m3-acceptance-verification) |
| Native concurrency | Two guests ran in separate cgroups. Cancelling one left the other running, and both workers were reused with exact output. An injected cleanup failure retired the worker and kept capacity charged. [Acceptance record](../reference/gvisor.md#m3-acceptance-verification) |
| Acceptance regression | On `f902694`, all 26 standard Linux AMD64 tests and 27 ARM64 tests passed, with all five gated Wasmtime tests on each. All ten native AMD64 tests and both benchmarks passed. Formatting, Clippy and 27 standard tests passed on macOS ARM64. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48670755646) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603) · [Benchmarks](../performance/benchmarks.md#m3-acceptance-regression) |

The first Linux run failed in the new cancellation test on both architectures. Its echo probe could acquire the only idle worker before the spin request, which then had no queue slot. Revision `9c0f0f1` starts the spin workload without that competing probe. The gated test verifies active cancellation from the guest's ready marker and confirms that the worker subsequently runs echo. [Initial CI](https://github.com/aamirabid-org/isolyn/actions/runs/48663202388) · [Passing replay](https://github.com/aamirabid-org/isolyn/actions/runs/48664177819)

M3 closed on December 11, 2026, with implementation and test revision `f902694`. The first native pass on `e32afe3` recorded only a single CPU throttle event. The test was strengthened to require sustained enforcement before acceptance. Native concurrent throughput, native ARM64 and limits across separate engine instances remain unmeasured. The PID cap bounds host tasks and does not establish a guest process limit. [Threat model](../security/threat-model.md#managed-execution) · [Execution contract](../reference/execution-contract.md#m3-managed-execution) · [M3 implementation plan](../records/m3/M3_PLAN.md)

## M4 acceptance

M4 closed on December 11, 2026, with revision `6913fdf`. The optional `isolyn` binary runs the managed engine through `isolyn run` and a loopback HTTP API. Selection, policy and admission stay in the engine. [API reference](../reference/api.md) · [Execution contract](../reference/execution-contract.md#m4-interfaces) · [Threat model](../security/threat-model.md#local-service)

| Criterion | Verified evidence |
|---|---|
| Same contract across interfaces | A table-driven suite sends 12 cases through the library, `isolyn run` and HTTP. It compares decisions, outcomes, exit codes, streams, truncation and error codes. Every response is validated against the published JSON schema. The suite passed with Wasmtime on Linux AMD64 and ARM64 and on macOS ARM64. On the native worker, HTTP and the CLI matched for the gVisor variant, and a policy rejection carried its decision. Native library behavior is covered by the existing native suite, not by the shared table. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48683721810) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48683779409) |
| Negative paths | All are tested: non-loopback binds, foreign and duplicate `Host`, browser origins and non-JSON bodies, oversized and slow bodies, the connection cap, unknown fields and workloads, limits above ceilings, an explicit runtime blocked by policy, and queue saturation. Also tested: deadlines that include queue time, startup rejection of unsafe or oversized configuration and digest mismatch, and logs free of guest data. |
| Disconnect and shutdown | A client disconnect cancelled the running execution. Capacity returned only after cleanup: with Wasmtime in CI, and with gVisor on the native worker in 33.3 ms with no cgroup or scratch left. Shutdown cancelled in-flight work and exited cleanly only when it had drained with no quarantined workers. [Native record](../reference/gvisor.md#m4-interface-verification) |
| Runtime regressions | On `6913fdf`, 47 standard Linux AMD64 tests and 48 ARM64 tests passed, with all five gated Wasmtime tests on each. All ten native tests, the native interface test and the matched runsc benchmark passed. Formatting, Clippy with and without the `cli` feature, and all tests passed on macOS ARM64. |
| Dependency boundary | The default library build excludes `hyper`, `hyper-util`, `toml` and `base64`, and the CI container fails otherwise. The `cli` feature adds 15 packages on Linux. |
| Published contract | The JSON schema, an example configuration and curl, Python and Node.js clients are published. CI started the release binary with the example configuration and ran all three clients against it. [Example server log](../benchmarks/m4-examples-linux-amd64-48683721810-server.log) |
| Service benchmark | The median paired overhead over in-process execution was 52.83 µs with a persistent connection and 107.91 µs with a fresh connection. [Benchmark record](../performance/benchmarks.md#m4-service-overhead) |

The following remain documented limitations:

- Native concurrent throughput, native ARM64 support and resource accounting across separate engine instances.
- Native service overhead was not benchmarked.
- A pipelining client is not detected as disconnected until its deadline.
- The service has no authentication, TLS or HTTP/2, and trusts local callers.
- Production hostile multi-tenant use still requires independent security review.

## M5 acceptance

M5 completed on December 11, 2026, with implementation and test revision `6764833`. Closure awaits the owner's acceptance. The closing regression is:
- Linux verification [48782848076](https://github.com/aamirabid-org/isolyn/actions/runs/48782848076): 63 standard tests on AMD64, 64 on ARM64, and 5 adversarial tests on each;
- native verification [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465): 17 native engine tests and 4 native service tests;
- the dependency policy [48783595128](https://github.com/aamirabid-org/isolyn/actions/runs/48783595128), against the advisory database current on that date.

The documentation commit `eecdb74` that followed also ran the full Linux suite, because the security matrix changed. On its first attempt, `http_slow_clients_during_saturation_are_bounded_and_release_everything` failed once on ARM64 with an empty response. A rerun of only that job passed on the same commit ([run](https://github.com/aamirabid-org/isolyn/actions/runs/48785199509), [log](../benchmarks/m5-linux-arm64-48785199509-slow-clients-failure.log)). This test had passed in every earlier run, and 20-way parallel stress on macOS did not reproduce it. The suspected cause is the test's timing assumption, not the service: its setup must finish inside the 1 s header window, and the interface tests run in parallel on 2 vCPUs. It is recorded as a test-robustness item for M6.

| Criterion | Verified evidence |
|---|---|
| Competitive comparison | All Tier B systems (Extism, nsjail, OpenSandbox with runc and gVisor) ran in the configurations approved at C1, three valid sessions each. Every system has raw data, harness scripts, runner metadata and labels within its isolation class. Excluded runs keep their evidence and root causes. Tier C is deferred by decision (KVM probe evidence kept). Tier D is a written source comparison. [Comparison](../performance/m5-competitive.md) |
| Reproducibility | Every figure is computed by checked-in scripts from checked-in raw data, and the index lists all 126 evidence files. CI fails on an unindexed file. [Index](../benchmarks/README.md) |
| Regression detection | CI compares ratios against per-CPU baselines with the D8 bands. A throwaway branch showed both the warning and the failure. The closing run landed on a CPU model without a baseline, so its ratios were recorded only. [Gate](../performance/benchmarks.md#m5-regression-gate) |
| Sustained execution | **Wasmtime, 30 minutes:** 37,200 requests, every one ending as expected; RSS +0.3%; threads and descriptors back to baseline. **Native, 15 minutes:** 3,840 requests; 361 disconnects matched by 361 cancellations; RSS +0.3%; snapshots clean. [Wasmtime soak](../performance/benchmarks.md#m5-wasmtime-service-soak) · [Native soak](../performance/benchmarks.md#m5-native-service-soak) |
| Native concurrency and overhead | One and two workers at client concurrency 1, 2 and 4 against direct runsc, on 2 vCPUs. HTTP adds 1.26 ms (persistent connection) and 0.99 ms (new connection). [Results](../performance/benchmarks.md#m5-native-concurrency-and-service-overhead) |
| Cleanup and recovery | One fault injected into each cleanup step: a cgroup that cannot be removed, a scratch mount that remains, and a scratch directory that cannot be removed. In each case the original outcome was kept, only the affected worker was quarantined, its capacity stayed charged, health and admission reported it exactly, and the other worker kept serving. The disconnect blocker was fixed and verified; the service health race was fixed. [Fault record](../reference/gvisor.md#m5-cleanup-fault-verification) · [Disconnect analysis](../records/m5/M5_NATIVE_DISCONNECT.md) |
| Dependency policy | `cargo-deny` and `cargo-audit` pass on both builds with no advisory ignored. The license inventory and the gVisor `20261207.3` review are recorded. [Dependencies](../security/dependencies.md) |
| Threat coverage | Every threat row is Verified except L9, a pipelining client, which is an accepted limitation. The matrix check runs in CI. [Matrix](../security/security-verification.md) |
| Randomized tests | Seeded generators cover selection, requests, configuration, HTTP parsing and admission races. Each run prints its seed. No seed has failed, so the regression list holds none. |
| Native conformance | `native_cli_and_http_agree_on_the_shared_cases` passed in the closing native run. |
| Maintainability | R4–R11 are done, each with tests. The crate package holds 56 files (131 KiB compressed) with no agent or evidence files, and CI checks this. |
| Developer experience | `examples/` is built and run in CI. The evaluation guide was rerun in full at `6764833` on macOS ARM64. Its sample output now shows the more specific rejection messages added in M5. [Guide](../guide/evaluation-guide.md) |
| Documentation accuracy | README, API, contract, threat model, architecture, benchmarks, release checklist and roadmap were updated at closure. Every claim links to evidence. |

M5 used 1,178 of the 1,500 approved Actions job-minutes at $0, including 77 of the 100-minute closure allowance. [Ledger](actions-ledger.md)

The following remain documented limitations or deferred items, not M5 blockers.

Comparison:
- Tier C microVM execution and performance are deferred to the advanced-runtime milestone (preferably M10) on representative hardware.
- OpenSandbox was not tested from inside the guest, without the network sidecar on runc, or in stricter configurations.
- Competitor throughput under concurrency was not measured.

Performance:
- Isolyn's Wasm p95 and p99 are worse than Extism's.
- There is no persistent compilation cache.
- There is no warm-sandbox mode.
- An nsjail execution is about 20 times faster than an Isolyn gVisor sandbox.

Operations:
- Native service RSS grew +108 KiB/h over the 15-minute soak, below the investigation threshold; kept as a watch item.
- Quarantined capacity returns only on restart, by design.
- Native support is AMD64 only and needs a dedicated root worker.
- One engine per host; no accounting across engine instances.
- Trusted supervisor costs fall outside workload cgroups.

Service:
- A pipelining client is not detected as disconnected until its deadline.
- There is no authentication, TLS or HTTP/2.
- One interface test, `http_slow_clients_during_saturation_are_bounded_and_release_everything`, failed intermittently once on ARM64 (see above); its timing margin is an M6 test-robustness item.

Release:
- Name clearance is pending.
- Cargo metadata, the changelog, contributor onboarding, the final security disclosure channel and third-party notices are M6 items.
- R16 is undecided.
- Production hostile multi-tenant use still requires independent security review.

