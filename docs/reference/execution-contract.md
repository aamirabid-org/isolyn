# Execution contract

<!-- description: What an Isolyn request can ask for and what a workload can rely on: runtime profiles, limits, requirements, outcomes and error codes in 0.1.0. -->

> **Status (2026-12-14).** This contract is what Isolyn 0.1.0 implements, an **experimental pre-release**. It is not a stable API: requests, results, error codes and configuration may change in any later release without a deprecation period. It makes no claim of production readiness and has not been independently reviewed. Until 2026-12-14 this page was titled "Execution contract (draft)"; the change records the release status and changes nothing in the contract.

A request names an operator-registered workload and carries bounded input bytes. The JSON transport encodes bytes as padded base64. WASI and native workloads both read standard input and write standard output and standard error. JSON business results are an application convention, not a universal guest ABI. The [M4 interfaces](#m4-interfaces) define the implemented request and result documents.

```json
{"workload":"transform","runtime":"auto","input_base64":"e30=","limits":{"timeout_ms":3000},"requirements":{"network":"denied"}}
```

Memory semantics must be reported by backend; reject requests that require a host RSS guarantee when only guest memory can be bounded. Operator maxima apply even when a caller omits limits. No arbitrary host paths, shell command strings or caller-selected image URLs.

Lifecycle: accepted -> running -> terminating (when needed) -> terminal. Terminal outcomes: succeeded, guest_failed, timed_out, cancelled, resource_exhausted, infrastructure_error. In both current profiles, resource_exhausted means the guest reached its memory limit. A request refused before execution returns a rejection with a stable error code instead of an outcome. Cleanup failure is an explicit infrastructure error with the original outcome retained for diagnosis. Cancellation and completion races resolve to one terminal result. A deadline includes queue time; document any separate compilation budget.

Return execution ID, selected backend, status, exit code when available, bounded stdout/stderr, truncation flags, queue and execution durations, and available resource metrics with units. Missing metrics are absent, not zero. No automatic retries of guest execution.

The private M2 backend interface covers capability declarations, typed artifact preparation, and execution with an absolute deadline, validated resource limits and an optional cancellation token. A result follows termination and cleanup. An explicit cleanup failure carries the original outcome.

## M1 library profile

`wasmtime::WasmtimeExecutor::register` accepts a binary module and an operator-supplied SHA-256 digest. Registration verifies the digest and validates the command and imports before saving a compiled artifact under an immutable name. Each artifact can contain up to 16 MiB of Wasm. Names contain 1–128 bytes. One executor admits at most 64 artifacts and 64 MiB of accepted Wasm source. Failed registrations consume no budget. Registration reports time spent in Wasmtime validation and compilation. It runs outside the execution deadline, with no enforced compiler time or resident-memory budget.

| Limit | M1 behavior |
|---|---|
| Input | At most 1 MiB |
| Deadline | At most 3 seconds from the library call. Wasmtime epoch interruption covers guest instantiation and execution. The store checks deadlines before and after host calls, and output checks between write chunks. WASI polling is rejected at registration. Synchronous native code or operating system work can overrun the deadline. |
| Memory | At most 64 MiB of one 32-bit guest linear memory. The store also limits tables to one with at most 16,384 elements. This is a guest allocation policy. Host RSS includes compiled code, store and runtime overhead, and transient host allocations. |
| Output | At most 64 KiB retained across stdout and stderr in write order. Excess bytes are discarded while writes continue to report success. Each stream has its own truncation flag. |

These are the default limits and hard ceilings of the profile. The execution timeout must be positive. Input and output may be empty. This profile uses in-process Wasmtime. Each call creates a fresh store with in-memory stdio, without inherited arguments, environment, preopens or sockets. TCP, UDP and name lookup are explicitly disabled. WASI clocks and randomness remain available, with a 64 KiB cap on each random request.

Execution is synchronous and exclusive per executor. Independent executors can run concurrently with separate engines, epochs and guest stores. Call from a synchronous or blocking thread outside async task execution. The synchronous WASI adapter can panic when entered directly from a Tokio task. The call joins the deadline worker and drops the guest store before returning. A result includes the artifact digest, outcome, optional exit code, captured streams and total elapsed time. Rejections use Rust errors.

`execute_cancellable` takes a one-way `CancellationToken`. The deadline worker checks the token at intervals of up to 2 ms, subject to scheduling, and advances the engine epoch when cancelled. Host call boundaries and output writes check the token independently. A cancellation observed before classification returns `Cancelled` with available output and no exit code. If the deadline has also elapsed, `TimedOut` takes precedence. Cancellation after classification leaves the terminal outcome intact. The library profile has no queue, execution IDs, cross-executor admission, resource metrics or transport.

Run local verification with `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo build --locked` and `cargo test --locked`. [GitHub Actions](../../.github/workflows/ci.yml) runs the standard and adversarial suites on separate hosted Linux AMD64 and ARM64 runners. The existing Docker launcher can also reproduce the adversarial job on a disposable Linux host or VM without credentials or production access.

```sh
sh scripts/verify-linux.sh linux/amd64 adversarial
# On an ARM64 Linux host, use linux/arm64.
```

The launcher sets the Linux opt-in only in the adversarial container. The container runs as an unprivileged user with networking disabled, a read-only filesystem and CPU, memory and PID limits. A 30-second watchdog has a five-second kill grace period. The four tests cover infinite-loop interruption, cancellation alongside an active peer, memory growth and capability denials. Keep the ignored-test and environment gates enabled.

## M2 checked execution

`WasmtimeExecutor::capabilities` returns the active profile. `WasmtimeExecutor::execute_checked` runs only if every supplied `Requirement` matches that profile. Numeric limits are still validated against the declared ceilings. Network and host filesystem requests are exact policy predicates. The checked path rejects access requirements that exceed the profile and would also reject a profile that grants access where a caller requires denial.

The Wasmtime profile accepts WASI Preview 1, provides in-process Wasm isolation, bounds guest linear memory, and interrupts cooperatively. Network and host filesystem access are denied. Requests for an OCI bundle, gVisor, host RSS, workload cgroup memory or supervisor-enforced interruption fail before guest execution. The existing `register`, `execute` and `execute_cancellable` paths keep their M1 signatures and behavior.

The native `GvisorExecutor` has its own checked profile for a static Linux AMD64 ELF. It uses workload cgroup memory accounting and supervisor-enforced interruption. Its filesystem profile denies host filesystem access and its network profile allows sandbox-local loopback only. The contract rejects a demand for total network denial, host RSS isolation, or a caller-provided OCI bundle. The operator opens the worker and provides the verified runtime, private scratch and delegated cgroup. [Native operator contract](gvisor.md)


## M3 managed execution

Open the runtime-specific executors, register artifacts in each worker, and transfer the executors to the managed `engine::Engine`. Use `register_workload` to bind a workload name to prepared artifact names, expected digests and runtimes. Every provided worker of a variant's runtime must hold the same digest for that binding. The engine registry admits up to 64 immutable workload names with one variant per runtime.

The operator's `Policy` orders allowed runtimes, sets ceiling values and supplies mandatory requirements. Host filesystem access is denied. A sandbox-local network profile requires explicit operator opt-in. Caller requirements apply in addition to the operator's requirements, and conflicting exact predicates reject the request. Both automatic and explicit requests must pass the same checks. An explicit request considers only the named runtime. `select` returns a candidate decision with reason codes and reserves no capacity. `execute` reevaluates the live pool, selects once, and returns the decision alongside the typed backend result. A request with no candidate returns the decision in its rejection. Guest and backend failures return through the selected executor without retrying another runtime.

Each transferred worker can service one request at a time. The engine also accepts a nonzero global in-flight limit and a queue capacity. Zero queue capacity rejects waiting. A queued call retains its selected runtime. Among waiters with idle workers, the oldest is served first. Deadline and cancellation checks precede admission. Backends receive the original deadline, so queue time reduces the budget available to execute. A queued cancellation or expiry returns an admission error and releases the queue entry. Active cancellation uses the existing token. The admission duration includes selection and time waiting for a worker, and the backend's elapsed duration in a managed result starts at submission.

Successful cleanup returns the worker and its global slot. A cleanup failure or unwind retires the worker and keeps capacity charged while live work could remain, including when that charge prevents further admission. Recovering that capacity requires operator remediation and a new engine. Calls block on the submitting thread. Admission limits apply within the engine instance. The native worker and Wasmtime host-resource limitations remain as documented for the individual profiles.

Each native execution runs in its own workload cgroup with a one-CPU bandwidth quota (`cpu.max` `100000 100000`) and a cap of 128 host tasks. Both limits cover every task in that cgroup, including the sandbox's Sentry, gofer and stub processes. The task cap is not a count of guest processes. Neither limit covers the trusted supervisor. [M3 acceptance verification](gvisor.md#m3-acceptance-verification)

## M4 interfaces

The `isolyn` binary, built with the `cli` feature, adds `check`, `run` and `serve` over the managed engine. All three build the engine from one operator configuration, and they parse requests and serialize results with the same code. Selection, policy, admission and cancellation remain in the engine. The binary only translates documents and bounds transport resources. [API reference](api.md) · [JSON schema](../api/isolyn-v1.schema.json)

- `isolyn check` validates the configuration. It verifies every artifact digest and prepares each artifact in every worker, then exits. Startup bounds the configuration size, worker and admission counts, connection count, artifact count and size, and the prepared bytes summed across workers.
- `isolyn run` reads one request document, or builds one from flags with input on standard input. It prints the same JSON as the HTTP API. It exits 0 for `succeeded`, 1 for any other terminal outcome, 2 for usage or configuration errors and 3 for a rejection.
- `isolyn serve` binds only to a loopback address. It requires a `Host` header naming the listener, rejects requests that carry `Origin` or a cross-site `Sec-Fetch-Site`, and requires `application/json` request bodies. It bounds headers, body size, body read time and open connections. Body limits account for base64 expansion.

An execution that reaches a backend returns HTTP 200 with its terminal outcome, including `infrastructure_error`. A rejection before execution returns its stable error code with the HTTP status listed in the API reference. The service holds at most `max_in_flight + max_queued` executions, each on one blocking thread. A request that finds no free slot is rejected with `queue_full` instead of waiting outside the engine. A client disconnect cancels the execution through the engine's token. The slot returns only after the backend reports cleanup.

Cross-interface conformance tests send the same requests through the library, `isolyn run` and HTTP, and compare the results. HTTP and CLI responses are validated against the published schema, and the code's wire names are checked against the schema's enumerations. The native workflow repeats execution, selection and disconnect cancellation through HTTP against the pinned gVisor worker.
