# Changelog

Isolyn follows [Semantic Versioning](https://semver.org/) for 0.x releases:
- a 0.y release may change the Rust API;
- a 0.y.z release does not.

The HTTP contract is versioned separately, as `/v1` with its published JSON
schema.

## 0.1.0 (unreleased)

The first release candidate. It is experimental and not for hostile
multi-tenant production use. No independent security review has been carried
out.

### Added

- `isolyn --version` and `isolyn --help`.
- The package declares `rust-version = "1.95"`. CI builds the crate with Rust 1.95.0, and builds and tests the packaged crate.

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
