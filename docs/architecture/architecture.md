# Architecture

The current implementation is a single Rust crate. Its library has blocking, backend-specific executors, and the optional `isolyn` binary exposes them through a CLI and a loopback HTTP API. Operators register digest-verified artifacts and invoke the executor that matches the artifact format. Each executor validates limits and exact capability requirements before entering its backend. Independent callers can retain separate Wasmtime engines and stores. The native executor requires an operator-managed Linux AMD64 worker.

```mermaid
flowchart TD
  H[isolyn run / loopback HTTP] --> J[JSON contract]
  J --> P
  A[Operator prepares runtime-specific artifacts] --> P[Engine workload registry and policy]
  P --> Q[Bounded admission]
  Q --> B[wasmtime::WasmtimeExecutor]
  Q --> C[gVisorExecutor on Linux AMD64]
  B --> D[WASI validation and fresh store]
  C --> E[Static ELF validation and fixed OCI bundles]
  E --> F[Pinned runsc systrap in a delegated cgroup]
  D --> G[Bounded result and confirmed cleanup]
  F --> G
```

The executors use typed prepared artifacts under a private statically dispatched backend interface. WASI modules and static native executables have separate formats and enforcement semantics. Operators prepare each artifact in its designated executor. The managed engine binds one logical workload to its approved variants after checking the digests in every worker of the corresponding runtime. The existing blocking executors remain available to embedders.

## M1 implementation

The library compiles at operator registration and keeps a prelinked Wasmtime instance template. Each invocation uses an independent store and a deadline worker. Exclusive access to the executor ensures an epoch increment can affect only the active invocation on that engine. The worker is joined before the executor admits another invocation. A shared retention budget caps captured stdout and stderr. The library links Wasmtime and wasmtime-wasi at 48.0.11 from the 48 LTS line, with the full resolution checked into `Cargo.lock`.

The draft treats deadlines as end-to-end, while epoch interruption applies to guest execution. The Wasmtime profile rejects `poll_oneoff` to avoid guest-controlled host sleeps. A hard deadline for native host work and a separate compilation budget remain open. Memory requests bound linear memory, with separate engine limits on tables and individual random requests. Hard host-level bounds require an externally supervised process boundary. See the [M1 security review](../security/m1-security.md).

## Runtime abstraction

The public executor validates registration and requests, then calls a private, statically dispatched backend with a typed prepared artifact. The Wasmtime backend owns its engine and stores, runs at most one guest per executor, joins the deadline worker and drops the store before returning. It returns structured outcomes independently of the registry name, digest and elapsed time supplied by the executor. Backend start failures, guest failures and cleanup failures retain their existing meanings.

Each runtime profile declares its artifact format, isolation boundary, memory accounting, deadline and cancellation semantics, network and host filesystem access, and numeric ceilings. Checked execution requires an exact match for every requested guarantee before admitting the work. The [runtime backend ADR](adr/0002-runtime-backend.md) records the interface and integration decisions.


## Native execution boundary

The native executor verifies the pinned runsc release and companion binaries, trusted scratch and cgroup v2 delegation. Every job gets a process-free sandbox and one workload subcontainer. The launcher supplies fixed OCI bundles, a read-only workload root and an empty gofer network namespace. The workload runs without host mounts, ambient credentials or Linux capabilities. The Sentry and gofer run under the workload cgroup. Trusted runtime commands and ancillary helpers use supervisor resources.

The launcher checks cgroup membership, memory, swap, CPU and PID controls before guest start. It supervises deadlines, cancellation and bounded streams. Teardown confirms that runtime state and the cgroup are gone and that no scratch mounts remain before removing the bundle. An unconfirmed teardown quarantines the executor. The library expects an operator-controlled root worker and exposes no privileged launcher socket. [Operator contract and verification evidence](../reference/gvisor.md)


## Managed selection and admission

The engine evaluates the same exact capability predicates for explicit and automatic requests. The operator defines the permitted runtimes in priority order, the resource ceilings and any mandatory requirements. Automatic selection uses that order only after policy, artifact, guarantee and limit checks. Sandbox-local networking requires operator opt-in. Candidate reasons record the selected runtime, an eligible lower-priority runtime and the first rejection for every excluded runtime.

After selection, an in-memory queue holds requests for their chosen runtime until a worker is available. Worker counts cap per-runtime concurrency and a separate limit caps aggregate in-flight work. Ready requests are served in arrival order among requests whose runtime has an idle worker. Admission never switches runtimes due to queue pressure. The original submission deadline applies throughout. An executor returns to the pool only after the backend confirms cleanup. Unconfirmed cleanup removes the executor and keeps its slot charged for the lifetime of that engine instance. [Execution contract](../reference/execution-contract.md#m3-managed-execution) · [M3 implementation plan](../records/m3/M3_PLAN.md)

## CLI and HTTP service

The `cli` feature adds a binary in the same crate. It does not change the library or its default dependencies. The binary builds one managed engine from an operator configuration and translates JSON documents to and from engine requests and reports. Selection, policy, admission and cancellation stay in the engine. [API reference](../reference/api.md)

The HTTP service runs HTTP/1.1 through `hyper` on a two-thread Tokio runtime. Connection handling is asynchronous, and execution is blocking. Each accepted execution takes one of `max_in_flight + max_queued` slots and runs on a blocking thread, where the engine's admission queue decides when it starts. The blocking thread pool is no larger than the slot count, so it never queues work. A request that finds no slot is rejected. Dropping a request future cancels its execution token. Hyper drops the future when it reads end-of-file from a client that disconnects mid-request. The slot is released after the engine returns, which happens only after the backend reports cleanup. The service logs each such cancellation with the execution ID. A keep-alive connection that sends no request within the header timeout (`service.header_timeout_ms`, 5 s by default) is closed, so an idle client reconnects before its next request. Health counts an execution as in flight until its service slot is released, so it never reports capacity the service cannot yet admit. After an unconfirmed cleanup it reports `degraded`, the number of retained slots and the remaining healthy workers per runtime.

