# CLI and local HTTP API

<!-- description: Reference for the isolyn CLI (check, run, serve), the local HTTP API with its JSON schema, error codes and exit statuses, and the TOML configuration. -->

The `isolyn` binary runs operator-registered workloads through the managed engine. It has three commands, and they share one configuration format and one JSON contract:

```sh
cargo build --release --features cli
target/release/isolyn check --config isolyn.toml        # validate and prepare, then exit
target/release/isolyn run --config isolyn.toml --workload echo < input   # one execution, in-process
target/release/isolyn serve --config isolyn.toml        # loopback HTTP API
```

The library build does not include the binary or its dependencies. Enable the `cli` feature to build it. [JSON schema](../api/isolyn-v1.schema.json) · [Example configuration](../api/examples/isolyn.toml) · [Execution contract](execution-contract.md#m4-interfaces)

## Configuration

The operator writes one TOML file. Paths are relative to that file. Unknown keys are rejected. Startup reads every artifact and checks its SHA-256 digest before any worker is created. It then prepares each artifact in every worker of its runtime. Any failure exits with status 2 before the service accepts a request.

| Section | Keys |
|---|---|
| `[policy]` | `priority`: allowed runtimes in preference order. `requirements`: guarantees every request must meet. `allow_sandbox_loopback`: needed for gVisor, whose sandbox keeps a private loopback interface. |
| `[admission]` | `max_in_flight` (1–256) and `max_queued` (0–4096). |
| `[limits]` | `timeout_ms`, `memory_bytes`, `output_bytes`: ceilings no request can exceed. |
| `[defaults]` | The same keys, applied when a request omits a limit. If absent, the ceilings are used. |
| `[wasmtime]` | `workers` (1–64). |
| `[gvisor]` | `workers` (1–16), `runsc_dir`, `scratch`, `cgroup_parent`. Linux AMD64 with the [native operator setup](gvisor.md) only. |
| `[service]` | `listen` (loopback address, default `127.0.0.1:7340`), `max_connections` (1–256, default 64), `header_timeout_ms` (default 5000), `body_timeout_ms` (default 10000). |
| `[[artifacts]]` | `name`, `runtime`, `path`, `sha256` (64 lowercase hex digits). |
| `[[workloads]]` | `name` and `variants`, a list of artifact names with at most one per runtime. |

Startup also enforces these bounds:

- The configuration file is at most 1 MiB.
- Each artifact is at most 16 MiB, with at most 64 artifacts per runtime and at most 64 workloads.
- Every artifact must be used by a workload.
- Each ceiling in `[limits]` must be within at least one configured runtime's maximum. Each value in `[defaults]` must be accepted by every configured runtime. For example, Wasmtime allows at most 3000 ms and gVisor requires at least 64 MiB of memory. `isolyn check` prints each runtime's maximums.
- Each worker holds its own prepared copy of every artifact for its runtime. Worker count times artifact size, summed over runtimes, is at most 256 MiB. This limit is checked from file sizes before any artifact is read.

## Endpoints

| Method and path | Body | Success |
|---|---|---|
| `POST /v1/executions` | `ExecutionRequest` | 200 `ExecutionResult` |
| `POST /v1/selections` | `ExecutionRequest` | 200 `SelectionResult`. Shows the decision without running anything or reserving capacity. |
| `GET /v1/workloads` | none | 200 `Workloads`, listing names, runtimes and digests |
| `GET /v1/health` | none | 200 `Health`, with capacity and quarantine counts |

```json
{"workload": "echo", "runtime": "auto", "input_base64": "aGVsbG8=",
 "limits": {"timeout_ms": 500}, "requirements": {"network": "denied"}}
```

`runtime` defaults to `auto`, and `input_base64` defaults to empty. Omitted limits take the operator defaults. `requirements` names exact guarantees, at most one value per guarantee. They are added to the operator's requirements, and a conflicting value is rejected. A named runtime goes through the same policy checks as automatic selection. The engine selects once and never retries on another runtime.

A response from a backend has status 200 and a terminal `outcome`: `succeeded`, `guest_failed`, `timed_out`, `cancelled`, `resource_exhausted` or `infrastructure_error`. A `resource_exhausted` result carries `"exhausted_limit": "memory_bytes"`: both runtimes report exhaustion only when the guest reaches its memory limit (Wasmtime linear memory, or the gVisor workload cgroup). `stdout_base64` and `stderr_base64` share the `output_bytes` budget, and the `*_truncated` flags report discarded bytes. `admission_us` covers selection and the wait for a worker. `elapsed_us` runs from submission to the result. The deadline starts at submission, so time spent queued counts against `timeout_ms`.

## Errors

Every rejection has the shape `{"error": {"code": ..., "message": ...}}`. It may also carry `execution_id`, and carries `decision` for `no_eligible_runtime`. Codes are stable, but messages are for people and may change. `isolyn run` prints the same document and exits with the status shown in the table.

| Code | HTTP | `run` exit | Meaning |
|---|---|---|---|
| `invalid_request` | 400 | 3 | Malformed JSON, unknown field, invalid base64, unknown runtime or requirement |
| `conflicting_requirements` | 400 | 3 | A requirement contradicts the operator's |
| `too_many_requirements` | 400 | 3 | More requirements than guarantee kinds |
| `unknown_workload` | 404 | 3 | No such workload |
| `no_eligible_runtime` | 422 | 3 | No runtime satisfies policy, guarantees, limits and input size. `decision` explains each candidate. For `invalid_limits`, the message names each rejected limit and its maximum. |
| `queue_full` | 503 | 3 | All execution slots and queue positions are taken |
| `admission_timed_out` | 503 | 3 | The deadline elapsed while queued |
| `cancelled` | 503 | 3 | Cancelled while queued |
| `runtime_unavailable` | 503 | 3 | The selected runtime lost its last healthy worker while queued |
| `capacity_quarantined` | 503 | 3 | All global capacity is held by executions with unconfirmed cleanup |
| `not_found` / `method_not_allowed` | 404 / 405 | HTTP only | Unknown path, or the wrong method (with `Allow`) |
| `unsupported_media_type` | 415 | HTTP only | `Content-Type` is not `application/json`, optionally with `; charset=utf-8`; or the request has a `Content-Encoding`, or a `Transfer-Encoding` other than `chunked` |
| `payload_too_large` | 413 | 3 | Body above the limit below |
| `request_timeout` | 408 | HTTP only | The body did not arrive within `body_timeout_ms` |
| `invalid_host` | 421 | HTTP only | `Host` does not name the listener, or the request uses absolute form |
| `origin_forbidden` | 403 | HTTP only | The request carries `Origin`, or a `Sec-Fetch-Site` value other than `none` |
| `too_many_connections` | 503 | HTTP only | Above `max_connections`. The connection is closed. |
| `shutting_down` | 503 | HTTP only | The service is stopping |
| `internal_error` | 500 | 3 | An unexpected server failure |

These codes appear inside an `ExecutionResult` with `outcome: infrastructure_error`, or as a diagnostic on a completed run: `runtime_error`, `cleanup_failed` (with `original_outcome`), `worker_quarantined` and `backend_error`. `isolyn run` exits 0 when the outcome is `succeeded`, 1 for any other outcome, and 2 for usage or configuration errors.

## Size limits

Base64 encodes every 3 bytes as 4 characters, padded. A request body may hold `4 × ⌈max_input / 3⌉ + 16 KiB`. With the 1 MiB input limit, that is 1,414,488 bytes. A larger declared `Content-Length` is refused before the body is read, and chunked bodies are counted as they arrive. A response holds at most `4 × ⌈output_bytes / 3⌉ + 4 + 8 KiB`, which is 95,580 bytes at the 64 KiB output ceiling. Diagnostic messages are truncated to 1 KiB. `isolyn check` prints both bounds for a configuration.

## Local exposure

The service is for trusted local callers and has no authentication. It binds only to loopback addresses and refuses any other address in the configuration or `--listen`. Three checks reject requests a web page could trigger:

- The `Host` header must name the listener, such as `127.0.0.1:7340` or `localhost:7340`. This blocks DNS rebinding.
- Any request carrying `Origin`, or a `Sec-Fetch-Site` value other than `none`, is rejected.
- `POST` requires `application/json`, which browsers cannot send cross-origin without a preflight.

Responses include no CORS headers. Logs record the execution ID, workload, runtime, outcome, error code and timings, and never record guest input, output or diagnostic messages.

## Admission and cancellation

The engine's bounded queue is the only work queue. The service holds at most `max_in_flight + max_queued` executions, each on one blocking thread. A request that finds no free slot is rejected with `queue_full` instead of waiting. If the client disconnects while its request is queued or running, the service cancels it through the engine's cancellation token. The slot is released only after the backend reports cleanup. An execution whose cleanup cannot be confirmed keeps its capacity charged, and `/v1/health` reports `degraded`. In `/v1/health`, `in_flight` counts every execution that holds a service slot and is not queued, including one the engine has finished but whose response is still being prepared; while it is counted, a new request may be rejected with `queue_full`.

Disconnect detection needs the server to read end-of-file on the connection. A client that pipelines further requests on the same connection is not detected until its deadline, so its execution runs to completion or timeout. `SIGINT` or `SIGTERM` stops accepting connections and cancels in-flight work. The service then waits up to the timeout ceiling plus 15 seconds for cleanup. It exits 0 only if every slot drained and no capacity is quarantined.

`isolyn run` cancels through the same token on `Ctrl-C`. It applies every configuration check but creates only one worker per runtime, since it runs a single execution.

## Examples

Start the example service from the repository root, then run any client:

```sh
target/release/isolyn serve --config docs/api/examples/isolyn.toml
sh docs/api/examples/curl.sh
python3 docs/api/examples/client.py
node docs/api/examples/client.mjs
```

The Python client uses only the standard library. The Node.js client uses the built-in `fetch` from Node.js 18 or later. CI runs all three against a release build. [curl](../api/examples/curl.sh) · [Python](../api/examples/client.py) · [Node.js](../api/examples/client.mjs)
