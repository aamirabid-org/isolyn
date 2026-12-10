# Roadmap

One permanent codebase. Benchmark and test as features land. Dates are estimates, not commitments.

| Milestone | Scope | Exit condition |
|---|---|---|
| M0 / week 1 | Foundation | Owner reviews docs, name and license; toolchain and Linux test host identified |
| M1 / weeks 2-3 | Wasmtime engine | Complete. Registered WASI execution and its deadline, memory, output and capability checks passed on Linux AMD64 and ARM64. |
| M2 / weeks 4-5 | Runtime abstraction and gVisor | Reviewed runtime checkpoint and verified Linux native backend with resource and cleanup tests |
| M3 / weeks 6-7 | Policy and admission | Fail-closed selection, cancellation, bounded concurrency and negative tests |
| M4 / weeks 8-9 | CLI and local API | Same contract across interfaces; loopback default; no public exposure |
| M5 / weeks 10-11 | Competitive engineering | Reproducible comparisons, dependency review and security regression suite |
| M6 / week 12 | Experimental v0.1.0 | Examples, documented limitations, release checks and owner approval |

## First implementation slice

Check Rust and Cargo availability. Initialize a single library crate with a CLI only if needed for a runnable example. Pin a compatible Wasmtime release. Implement a registered local WASI fixture that reads stdin and writes stdout. Add tests for success, malformed artifact, bounded output and denied capabilities; add deadline and memory tests before expanding the interface. Run fmt, clippy and tests. Record actual results. Do not add gVisor, HTTP or SDK scaffolding until the first slice works.

## M1 verification

| Status | Requirement |
|---|---|
| Complete locally | Artifact registration and request bounds, memory admission, output capture, trap handling, cancellation signaling, cleanup and concurrent executor separation. Stable Rust 1.100.1 on arm64 macOS passed formatting, Clippy, compilation and 13 tests. |
| Complete locally | Matched direct Wasmtime echo measurements for warm and cold execution, compilation, registration and concurrent throughput. Raw samples and reproduction commands are in the [benchmark record](BENCHMARKS.md). |
| Complete locally | WASI host-call, resource-boundary, dependency advisory and license metadata reviews. See the [M1 security review](M1_SECURITY.md). |
| Verified on Linux AMD64 | Formatting, Clippy, compilation and all 13 standard tests passed. All four gated adversarial tests passed in the separate container job. [Standard job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968460), [adversarial job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968210) |
| Verified on Linux ARM64 | Formatting, Clippy, compilation and all 13 standard tests passed. All four gated adversarial tests passed in the separate container job. [Standard job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968686), [adversarial job](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300/job/149411968402) |
| Verified on Linux AMD64 | The matched echo benchmark passed. Its 978 raw measurements reproduce the CI summary. Raw samples, runner metadata and limits on interpretation are in the [benchmark record](BENCHMARKS.md#matched-linux-echo-baseline). |

M1 was approved for closure on December 10, 2026. All five jobs passed in [GitHub Actions run 48619052300](https://github.com/aamirabid-org/isolyn/actions/runs/48619052300) for implementation commit `9f79b61`. The adversarial suite verified guest epoch interruption, active cancellation with a concurrent peer, memory growth limits and capability denials. The in-process backend still has no hard host RSS or native-code deadline guarantee.

## M2 first checkpoint

The runtime checkpoint was approved and pushed as `ba05a81`. All five jobs passed in [GitHub Actions run 48623367863](https://github.com/aamirabid-org/isolyn/actions/runs/48623367863). The standard suite passed 15 tests on each of Linux AMD64 and ARM64, and the separate adversarial jobs passed all four gated tests on each architecture.

The matched Wasmtime comparison was repeated against M1 on the development host and on Linux AMD64. The [benchmark record](BENCHMARKS.md#m2-runtime-checkpoint-linux) links both sets of samples and explains the timing differences. No reproducible abstraction regression was established in these comparisons.

## M2 native slice

The local gVisor implementation accepts registered static Linux AMD64 executables and assembles a fixed OCI bundle for pinned `runsc`. The adapter checks cgroup controllers and read-backs before guest start and treats unconfirmed cleanup as a terminal infrastructure failure. Formatting, Clippy, build and 20 local tests passed on macOS ARM64. The native fixture built as a static AMD64 ELF without being executed. Native runtime verification is in progress on a disposable Linux runner. [Operator contract and verification](GVISOR.md)

The first manual GitHub-hosted AMD64 run passed environment, integrity and cgroup delegation checks. All five native tests failed to confirm cleanup and no benchmark samples were collected. A follow-up run traced cleanup failure to runsc’s persistent gofer network namespace bind mount and confirmed a separate detached Sentry exit-status race. The fixes require a passing hosted rerun before native workload, isolation, resource enforcement, cancellation, cleanup, cross-backend results and the matched direct `runsc` baseline can be accepted. [Hosted feasibility and verification](GVISOR.md#hosted-amd64-feasibility)
