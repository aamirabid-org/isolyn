# Changelog

<!-- description: Changes in each Isolyn release, starting with the 0.1.0 experimental pre-release, and the versioning rules for the Rust API and the HTTP contract. -->

Isolyn follows [Semantic Versioning](https://semver.org/) for 0.x releases:
- a 0.y release may change the Rust API;
- a 0.y.z release does not.

The HTTP contract is versioned separately, as `/v1` with its published JSON
schema.

## 0.1.1 (unreleased)

A security maintenance release. It updates Wasmtime and changes nothing
else in Isolyn's code, configuration, contract or results. It is still an
experimental pre-release, not independently security reviewed and not
intended for hostile multi-tenant production use.

### Security

- **Wasmtime 48.0.11 to 48.0.12**, with `wasmtime-wasi` and the crates they
  depend on (Cranelift 0.135.12, Pulley and Wiggle 48.0.12). No other
  dependency changed. On 2026-12-17, Wasmtime published three advisories
  against 48.0.11, all fixed in 48.0.12:

  | Advisory | Severity (upstream) | Affects | Isolyn 0.1.0 |
  |---|---|---|---|
  | [GHSA-gcf4-4grr-pjg8](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-gcf4-4grr-pjg8), RUSTSEC-2026-0691: nested Wasm entry on an async fiber gets a fresh stack limit | Medium | Component model guests on async fibers with a raised `max_wasm_stack` | Not affected under its stated conditions: Isolyn disables the component model and calls Wasmtime synchronously |
  | [GHSA-pjcp-54pf-p75p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pjcp-54pf-p75p), RUSTSEC-2026-0692: Winch `table.copy`, `table.fill` and `table.init` desynchronise the stack pointer | High | The Winch compiler only | Not affected: Isolyn builds Wasmtime with the Cranelift compiler only, so Winch is not compiled in |
  | [GHSA-2fwf-9c8x-wc25](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-2fwf-9c8x-wc25), RUSTSEC-2026-0693: GC on another thread misses Wasm stack roots | Low | Host functions that move their `Caller` or `Store` to another thread during a call | Not affected under its stated conditions: Isolyn's host functions are the WASI Preview 1 synchronous bindings, and each store stays on the thread that runs the execution |

  The applicability assessment comes from reading Isolyn's source and
  configuration against each advisory's stated conditions. It was not
  tested with an exploit. Update anyway: `cargo audit` and `cargo deny`
  report 0.1.0 as vulnerable, and 0.1.0 pins `wasmtime = "=48.0.11"`, so
  no lockfile update can move it to the fixed version.

### Documentation

No code or behavior change.

- Cleanup failure: the documentation now says plainly that admission and
  quarantine accounting live in the running engine's memory, and that a
  restart neither inspects the host nor confirms cleanup.
- Benchmarks: statistical wording in the competitive comparison and on the
  website was corrected, with dated notes. Five-round sessions no longer claim
  95% intervals excluding zero, the matched runsc comparison no longer reads as
  equivalence, and the weak csv-to-json session is marked. No measurement
  changed.
- Benchmarks: the matched runsc comparison now covers all 17 completed runs
  from M2 to M6, not seven. Isolyn's median ranged from 2.7% below to 5.8%
  above direct runsc across them; the earlier wording understated that range.
  Nine datasets that existed only as CI artifacts are committed, and the
  analysis script checks an explicit inventory. The v0.1.0 figures are
  unchanged.
- The README, the website copy and the documentation were edited for accuracy
  and consistency.

## 0.1.0

The first release. Isolyn is experimental and is not intended for hostile
multi-tenant production use. It has not been independently security reviewed.
The [limitations](docs/guide/limitations.md) page lists what it does not do.

### Added

- **Execution engine.** One lifecycle, policy and result format for two runtimes:
  - WASI Preview 1 modules on Wasmtime 48.0.11, in process;
  - static Linux AMD64 executables in gVisor (runsc `20261207.3`, systrap platform), with a fresh sandbox for every execution.
- **Operator configuration.** Artifacts are registered by name and pinned by SHA-256. Workloads list their variants. The configuration sets runtime priority, ceilings and defaults for deadline, memory and output, and admission bounds.
- **Policy.**
  - Network, host filesystem and environment access are denied by default.
  - A request can narrow the policy but never widen it.
  - A request that no runtime can meet is refused with a stable error code, never run with weaker isolation.
- **Results.**
  - Outcomes: `succeeded`, `guest_failed`, `timed_out`, `cancelled`, `resource_exhausted` and `infrastructure_error`.
  - A failed teardown is reported as `cleanup_failed`, which keeps the original outcome.
  - Captured output is bounded and marked when truncated.
  - The routing decision is reported with every result.
- **Cleanup and capacity.**
  - A result is final only after teardown is confirmed.
  - A worker whose cleanup fails is quarantined.
  - The worker pool and queue are bounded.
- **Interfaces.** Three interfaces return the same results and errors:
  - the Rust library;
  - the CLI, with `check`, `run`, `serve`, `--version` and `--help`;
  - the loopback HTTP service, with `/v1` routes and a published JSON schema.
- **Verification.**
  - A security verification matrix names the test for each guarantee.
  - Native gVisor and adversarial suites run in CI.
  - A benchmark regression gate runs in CI.
- **Toolchain.** The package declares `rust-version = "1.95"`. CI builds the crate with Rust 1.95.0, and builds and tests the packaged crate.
- **Release artefacts.** Linux AMD64 and ARM64 binaries, each with an SBOM, third-party licence notices and SHA-256 checksums.

### Breaking changes

The Wasmtime executor types moved from the crate root into the
`isolyn::wasmtime` module (review item R16). This mirrors `isolyn::gvisor`.

| Before | After |
|---|---|
| `isolyn::Executor` | `isolyn::wasmtime::WasmtimeExecutor` |
| `isolyn::ExecutionError` | `isolyn::wasmtime::WasmtimeError` |
| `isolyn::CheckedExecutionError` | `isolyn::wasmtime::CheckedWasmtimeError` |
| `isolyn::Execution` | `isolyn::wasmtime::WasmExecution` |

Only names and paths change:
- every method, variant and field is unchanged, including
  `CheckedWasmtimeError::UnsupportedRequirement` and
  `CheckedWasmtimeError::Execution`;
- `engine::Worker::Wasmtime`, `engine::CompletedExecution::Wasmtime` and
  `engine::BackendError::Wasmtime` now hold the renamed types.

Shared types stay at the crate root:
- `Limits`, `Outcome` and `CapturedStream`;
- `CancellationToken`, `Registration` and `RuntimeError`;
- `Requirement`, `Access` and the other capability types;
- `sha256`, `Sha256Digest` and the size constants.

The HTTP contract and the CLI are unchanged.
