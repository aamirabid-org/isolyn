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
