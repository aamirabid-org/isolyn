# Product requirements

## Audience and scope

The initial user operates a SaaS or workflow service that runs short-lived custom functions. Some functions are supplied as WebAssembly; others need a Linux executable and dependencies. The service should not need separate lifecycle and policy integrations for each backend.

The first release is a single-node Rust library and local HTTP service. Linux is the supported service target; macOS can be used for Wasmtime development. Linux integration tests require a separate Linux environment.

## Required behavior

> **Clarification (2026-12-14).** R2 used to read "Execute a registered OCI workload via gVisor". As implemented in 0.1.0, and as the [gVisor reference](../reference/gvisor.md) describes, the native runtime accepts only one operator-registered, statically linked, non-PIE Linux AMD64 ELF executable per workload. Isolyn generates the OCI sandbox and workload bundles for each execution from that executable. It does not run OCI images, container images, dynamically linked programs or arbitrary Linux workloads. Callers cannot choose images, paths, mounts or bundle contents. The audience paragraph above names a "Linux executable and dependencies"; in 0.1.0 the dependencies must be linked into that single static executable. The architecture, scope and runtime-specific guarantees are unchanged.

| ID | Requirement | Acceptance |
|---|---|---|
| R1 | Execute a registered WASI module | Known input produces expected output; invalid artifacts fail explicitly |
| R2 | Execute a registered static Linux executable in a gVisor sandbox | Operator-registered, statically linked, non-PIE Linux AMD64 ELF executable, digest-verified; Isolyn generates the OCI bundles internally; verified runsc backend; no fallback to ordinary host execution |
| R3 | Select backend by artifact and policy | Unsupported combinations rejected before execution; explicit selection cannot bypass policy |
| R4 | Bound resources | Deadline, memory, output and concurrency limits tested; unsupported limits rejected |
| R5 | Deny network and host filesystem access by default | Negative tests for each supported backend; no inherited secrets |
| R6 | Cancel and clean up | Terminal result only after termination is confirmed or cleanup failure is reported |
| R7 | Expose consistent results | Library, CLI and HTTP use the same status and error semantics |
| R8 | Measure overhead | Reproducible direct-backend and service benchmarks with comparable workloads |

Artifacts are registered by a trusted operator initially. Arbitrary uploads, remote image pulls from callers, persistent sessions, distributed scheduling, GPU, Firecracker, public multi-tenant hosting and general-purpose agent orchestration are out of scope. Network allowlists and secret injection are deferred. No mandatory external database or broker.

The initial release is experimental. Production hostile multi-tenant use requires additional security review.
