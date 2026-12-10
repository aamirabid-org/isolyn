# Architecture

Use a modular Rust library with a thin CLI and HTTP adapter. Start with one crate and modules for contract, policy, backend, execution and admission. Tokio is a candidate for orchestration; Wasmtime for WASI execution; Axum for HTTP. Pin versions after checking compatibility and advisories.

```mermaid
flowchart TD
  A[Library / CLI / HTTP] --> B[Validate request and resolve artifact]
  B --> C[Policy and capability checks]
  C --> D[Admission and deadline]
  D --> E[Execution supervisor]
  E --> F[Wasmtime]
  E --> G[gVisor via OCI runtime]
  F --> H[Bounded result and cleanup]
  G --> H
```

The operator registers immutable artifacts with a digest, type, entrypoint and permitted backend. A WASI module and OCI image are not interchangeable. Auto selection only considers registered compatible variants of the same workload; do not compile or translate arbitrary code automatically.

The backend reports supported capabilities, availability and limit semantics. Policy evaluation intersects caller requests with operator constraints. Reject unknown capabilities and unsupported requirements. Isolation requirements are explicit backend/boundary predicates, not a numeric security ranking.

For Wasmtime, use fresh stores, no inherited WASI environment or preopened directories, bounded streams, memory limiting and interruption. A guest linear-memory cap is not a host RSS cap. Compilation and host calls need separate bounds. For gVisor, use a verified runsc configuration with restricted mounts, network disabled, bounded cgroups and a supervisor that can terminate the entire workload. Do not expose a privileged runtime socket to callers.

Use in-memory admission and execution state initially. Do not promise durable recovery. Track cleanup failures and stop admitting work when resource accounting is unreliable. Use structured logs without input/output contents by default.

## M1 implementation

The library compiles at operator registration and keeps a prelinked Wasmtime instance template. Each invocation uses an independent store and a deadline worker. Exclusive access to the executor ensures an epoch increment can affect only the active invocation on that engine. The worker is joined before the executor admits another invocation. A shared retention budget caps captured stdout and stderr. The library links Wasmtime and wasmtime-wasi at 48.0.11 from the 48 LTS line, with the full resolution checked into `Cargo.lock`.

The draft treats deadlines as end-to-end, while epoch interruption applies to guest execution. The M1 profile rejects `poll_oneoff` to avoid guest-controlled host sleeps. A hard deadline for native host work and a separate compilation budget remain open. Memory requests bound linear memory, with separate engine limits on tables and individual random requests. Hard host-level bounds require an externally supervised process boundary. See the [M1 security review](M1_SECURITY.md).

## M2 runtime checkpoint

The public executor validates registration and requests, then calls a private, statically dispatched backend with a typed prepared artifact. The Wasmtime backend owns its engine and stores, runs at most one guest per executor, joins the deadline worker and drops the store before returning. It returns structured outcomes independently of the registry name, digest and elapsed time supplied by the executor. Backend start failures, guest failures and cleanup failures retain their existing meanings.

Each runtime profile declares its artifact format, isolation boundary, memory accounting, deadline and cancellation semantics, network and host filesystem access, and numeric ceilings. Checked execution requires an exact match for every requested guarantee before admitting the work. The executor remains bound to Wasmtime throughout the checkpoint. The [runtime backend ADR](adr/0002-runtime-backend.md) records the interface and the proposed native integration.
