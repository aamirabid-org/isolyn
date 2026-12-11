# M4 interface plan

Status: complete. Approved on December 11, 2026, with decisions D1–D5 and the refinements below. Closed on December 11, 2026, with revision `6913fdf`. [Acceptance record](../../project/roadmap.md#m4-acceptance)

Approved refinements:

- The managed engine remains the single source of selection, policy and admission logic.
- Blocking execution is bounded by the engine's own in-flight and queue capacity, with no additional hidden queue.
- Client-disconnect cancellation is verified explicitly, including release of capacity after cleanup.
- The service enforces loopback-only exposure, Host validation, strict JSON content types and browser-origin restrictions.
- Request and response limits account for base64 expansion.
- Aggregate configuration size and startup resource consumption are bounded.
- Error codes are stable and checked by cross-interface conformance tests.
- Persistent and fresh HTTP connections are benchmarked separately.
- The default library build does not depend on the service dependencies.
- The JSON schema is published with curl, Python and Node.js examples.

Native concurrent throughput, native ARM64 support and resource accounting across engine instances remain documented limitations outside M4.

M4 adds one `isolyn` binary over the existing managed engine. `isolyn serve` exposes a loopback HTTP API, and `isolyn run` executes in-process. The library, CLI and HTTP must report the same decisions, outcomes and errors (PRD R7), and the service overhead must be measured (R8). Arbitrary uploads, caller-supplied images, remote exposure, authentication, persistent state and multi-node operation remain out of scope.

## 1. Operator configuration

The operator supplies one configuration file at startup. It declares the following:

- Runtime priority, mandatory requirements, limit ceilings and default limits.
- Opt-in to sandbox loopback networking.
- Queue capacity, global in-flight limit and worker count per runtime.
- Artifacts, each with a path and an expected SHA-256 digest.
- Workload bindings.
- On Linux, the native runtime, scratch and cgroup settings.

Startup reads, verifies and prepares every artifact in every worker before the listener opens. A digest mismatch, unknown key, invalid limit or failed backend check aborts startup with a non-zero exit. Nothing falls back to a reduced configuration. There is no registration endpoint and no reload. Changing the configuration requires a restart.

## 2. Wire contract

The request names a workload, a runtime preference (`auto`, `wasmtime` or `gvisor`), base64 input, optional limits and optional requirements. Omitted limits take the operator defaults. Supplied limits must not exceed the ceilings. Requirements use stable snake-case names for the existing `Requirement` predicates. Unknown fields are rejected.

The response carries the following:

- A generated execution ID.
- The selection decision with reason codes for each candidate.
- The artifact digest and terminal outcome.
- The exit code, when available.
- Base64 stdout and stderr with truncation flags.
- Admission and execution durations in microseconds.

Absent metrics are omitted, not zero. The execution contract will define the JSON schema and a single error table. The table maps each `EngineError` and backend error to a stable `error.code`, an HTTP status and a CLI exit code.

A request that reaches a backend returns HTTP 200 with its terminal outcome, including `infrastructure_error` for cleanup failure. Rejections before execution use 4xx or 5xx with the error code. Examples are malformed input, unknown workload, no eligible runtime with the decision attached, full queue, expiry or cancellation while queued, and quarantined capacity. The engine never retries another runtime.

## 3. HTTP service

- Bind to `127.0.0.1` by default. Refuse any non-loopback address in M4.
- Endpoints:
  - `POST /v1/executions` runs a request.
  - `POST /v1/selections` returns a decision without reserving capacity.
  - `GET /v1/workloads` lists the configured workloads.
  - `GET /v1/health` reports available and quarantined capacity.
- Derive the body limit from the input ceiling. Bound header size, header read time, body read time and open connections. The engine's bounded queue is the only work queue. Each admitted request blocks one thread, and connections beyond the bound are refused.
- Cancel an execution through the existing token when its client disconnects. Capacity returns only after confirmed cleanup.
- Log the execution ID, workload, runtime, outcome and durations. Never log input, output or the environment.
- On shutdown, stop accepting, cancel in-flight work and wait for cleanup. Exit non-zero if any cleanup is unconfirmed.

## 4. CLI

- `isolyn check --config FILE` validates and prepares the configuration, prints the active profiles and exits.
- `isolyn run --config FILE WORKLOAD [--runtime R] [limit flags] < input` builds the same engine in-process and prints the same JSON response. Ctrl-C cancels through the token.
- `isolyn serve --config FILE [--listen 127.0.0.1:PORT]` runs the service.

## 5. Code structure

Keep one crate. Add `src/main.rs` and a service module behind a default-off `cli` feature, so library users do not pull HTTP, JSON or configuration dependencies. Split into a workspace only if the feature boundary becomes hard to maintain.

## 6. Verification

- **Conformance.** One table-driven suite sends identical cases through the library, `isolyn run` and HTTP. It compares decisions, outcomes, exit codes, streams, truncation and error codes. Wasmtime cases run in the existing Linux jobs on AMD64 and ARM64. Native cases run in the native workflow.
- **Negative paths:**
  - Non-loopback bind refused.
  - Oversized body, invalid base64, unknown fields and unknown workload rejected.
  - An explicit runtime blocked by policy is rejected.
  - Limits above the ceilings are rejected.
  - Queue saturation over HTTP is refused.
  - The deadline includes queue time.
  - Client disconnect cancels the work, and capacity returns only after cleanup.
  - A configuration digest mismatch aborts startup.
  - Guest data never appears in logs.
- **Benchmark (R8).** Compare the HTTP round trip with an in-process `Engine::execute` for the existing echo workload. Measure uncontended pairs and concurrent throughput at a fixed client concurrency on hosted Linux AMD64. Keep the raw samples and environment details.

M4 exits when all three interfaces pass the shared conformance suite and the negative paths, both runtime profiles pass their existing regression suites, and the service benchmark is recorded.

## Decisions for review

| ID | Decision | Recommendation |
|---|---|---|
| D1 | HTTP stack | `hyper` 1 with `hyper-util` on the `tokio` already in the dependency tree. It gives direct control of body, header and connection bounds and detects disconnects. `axum` adds routing that four endpoints do not need. A synchronous server such as `tiny_http` makes disconnect detection harder. |
| D2 | Configuration format | TOML through `serde`, rejecting unknown keys. |
| D3 | Cancellation | Client disconnect only. A cancel endpoint needs addressable execution state across connections and can follow later. |
| D4 | SDK scope | The handover names an SDK, but the PRD and roadmap do not. Keep the Rust library as the SDK and publish the JSON schema of the wire contract. Defer client libraries in other languages until after v0.1.0. |
| D5 | Argument parsing | Standard-library parsing for three subcommands, adding no dependency. |

[Roadmap](../../project/roadmap.md) · [Execution contract](../../reference/execution-contract.md) · [Threat model](../../security/threat-model.md)
