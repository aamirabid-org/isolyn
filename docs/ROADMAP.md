# Roadmap

One permanent codebase. Benchmark and test as features land. Dates are estimates, not commitments.

| Milestone | Scope | Exit condition |
|---|---|---|
| M0 / week 1 | Foundation | Owner reviews docs, name and license; toolchain and Linux test host identified |
| M1 / weeks 2-3 | Wasmtime engine | Registered WASI command executes; deadline, memory, output and capability tests pass |
| M2 / weeks 4-5 | gVisor | Verified Linux backend; compatible artifact contract and cleanup tests |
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
| Prepared | GitHub Actions runs standard checks and the resource-limited adversarial suite on AMD64 and ARM64, plus a dedicated AMD64 matched benchmark with raw results and runner metadata. |
| Pending hosted verification | After the workflow is pushed, verify that all four gated tests pass on both architectures. They cover guest epoch interruption, in-flight cancellation with an active peer, memory growth and capability denials. |
| Pending evidence | Record the hosted Linux test results and preserve the matched benchmark artifact in the benchmark record. |

M1 remains open pending Linux verification.
