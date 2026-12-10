# Architecture

The current implementation is a single Rust library with blocking, backend-specific executors. Operators register digest-verified artifacts and invoke the executor that matches the artifact format. Each executor validates limits and exact capability requirements before entering its backend. Independent callers can retain separate Wasmtime engines and stores. The native executor requires an operator-managed Linux AMD64 worker.

```mermaid
flowchart TD
  A[Operator registers an artifact] --> B[Wasmtime Executor]
  A --> C[gVisorExecutor on Linux AMD64]
  B --> D[WASI validation and fresh store]
  C --> E[Static ELF validation and fixed OCI bundles]
  E --> F[Pinned runsc systrap in a delegated cgroup]
  D --> G[Bounded result and confirmed cleanup]
  F --> G
```

The executors use typed prepared artifacts under a private statically dispatched backend interface. WASI modules and static native executables have separate formats and enforcement semantics. Registration and execution remain bound to an explicit executor. CLI and HTTP adapters, adaptive selection, and shared admission are roadmap work.

A future selection layer should consider only registered compatible variants of the same workload and apply operator constraints before admission. Match isolation, access and accounting requirements as explicit predicates. Stop admitting work when cleanup cannot be confirmed. Admission state starts in memory. Structured diagnostics should omit guest input and output by default.

## M1 implementation

The library compiles at operator registration and keeps a prelinked Wasmtime instance template. Each invocation uses an independent store and a deadline worker. Exclusive access to the executor ensures an epoch increment can affect only the active invocation on that engine. The worker is joined before the executor admits another invocation. A shared retention budget caps captured stdout and stderr. The library links Wasmtime and wasmtime-wasi at 48.0.11 from the 48 LTS line, with the full resolution checked into `Cargo.lock`.

The draft treats deadlines as end-to-end, while epoch interruption applies to guest execution. The Wasmtime profile rejects `poll_oneoff` to avoid guest-controlled host sleeps. A hard deadline for native host work and a separate compilation budget remain open. Memory requests bound linear memory, with separate engine limits on tables and individual random requests. Hard host-level bounds require an externally supervised process boundary. See the [M1 security review](M1_SECURITY.md).

## Runtime abstraction

The public executor validates registration and requests, then calls a private, statically dispatched backend with a typed prepared artifact. The Wasmtime backend owns its engine and stores, runs at most one guest per executor, joins the deadline worker and drops the store before returning. It returns structured outcomes independently of the registry name, digest and elapsed time supplied by the executor. Backend start failures, guest failures and cleanup failures retain their existing meanings.

Each runtime profile declares its artifact format, isolation boundary, memory accounting, deadline and cancellation semantics, network and host filesystem access, and numeric ceilings. Checked execution requires an exact match for every requested guarantee before admitting the work. The [runtime backend ADR](adr/0002-runtime-backend.md) records the interface and integration decisions.


## Native execution boundary

The native executor verifies the pinned runsc release and companion binaries, trusted scratch and cgroup v2 delegation. Every job gets a process-free sandbox and one workload subcontainer. The launcher supplies fixed OCI bundles, a read-only workload root and an empty gofer network namespace. The workload runs without host mounts, ambient credentials or Linux capabilities. The Sentry and gofer run under the workload cgroup. Trusted runtime commands and ancillary helpers use supervisor resources.

The launcher checks cgroup membership, memory, swap, CPU and PID controls before guest start. It supervises deadlines, cancellation and bounded streams. Teardown confirms that runtime state and the cgroup are gone and that no scratch mounts remain before removing the bundle. An unconfirmed teardown quarantines the executor. The library expects an operator-controlled root worker and exposes no privileged launcher socket. [Operator contract and verification evidence](GVISOR.md)
