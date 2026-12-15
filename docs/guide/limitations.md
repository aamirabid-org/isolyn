# Limitations

This page lists what Isolyn does not do, or does not do well, as of 0.1.0.
Each item links to the evidence or the design document behind it.

## Security

- **No independent security review.** Isolyn is experimental, and hostile
  multi-tenant production use needs an independent review first
  ([threat model](../security/threat-model.md)).
- **Trusted operator and callers.** The operator, the configuration, the
  artifact registry and the HTTP callers are trusted. Guest artifacts and their
  input are not.
- **Wasmtime shares the host process.**
  - Interruption is cooperative: synchronous native code or operating-system
    work can overrun a deadline.
  - Memory limits apply to the guest's linear memory, not to host RSS.
  - Use gVisor when you need a separate kernel boundary
    ([execution contract](../reference/execution-contract.md)).
- **gVisor supervisor costs fall outside the workload's cgroup.** The PID cap
  counts gVisor's own processes. It is not a process limit visible to the
  guest.

## Runtimes and platforms

- **gVisor runs on Linux AMD64 only.** It needs a dedicated root worker, the
  pinned runsc release and delegated cgroup v2. ARM64 and macOS refuse it
  ([compatibility](compatibility.md)).
- **Supported artifacts.** The gVisor runtime runs static executables only, not
  dynamically linked binaries or container images. The Wasmtime runtime runs
  WASI Preview 1 command modules only: no component model, no WASI Preview 2
  and no host functions.
- **No network allowlists or secret injection.** Network access is either
  denied or limited to sandbox-local loopback.

## HTTP service

- **Local use only.** The service binds only to loopback and has no
  authentication, TLS or HTTP/2.
- **Pipelining clients.** A client that pipelines requests is not detected as
  disconnected until its deadline (threat L9 in the
  [security verification matrix](../security/security-verification.md)).

## Performance

These figures come from hosted runners, and the details are in the
[competitive comparison](../performance/m5-competitive.md#49-positioning):
- **Wasm tails.** Isolyn's p95 and p99 latencies for fresh Wasm instances were
  higher than Extism's, although its medians were lower.
- **No compilation cache.** Every new process recompiles each module, which
  took 49–113 ms per module on hosted runners.
- **No warm instances or sandboxes.** Every execution starts fresh. Systems that
  reuse instances, and nsjail (about 20 times faster than a gVisor sandbox),
  are faster.

## Operations

- **Quarantined capacity returns only on restart.** A worker whose cleanup failed
  is never reused. When it stops, `serve` exits non-zero if any worker is quarantined.
- **Admission accounting is in memory.** Charged and quarantined capacity is
  tracked by the running engine only. A restarted engine starts with no charged
  slots and does not inspect the host for leftovers from the previous process,
  so a restart is not evidence that the host is clean. Inspect it first
  ([troubleshooting](troubleshooting.md#cleanup_failed-and-degraded-health)).
- **One engine per host.** Several engine instances on one host do not share
  admission or resource accounting.
- **A small memory growth to watch.** In the 15-minute native soak, service RSS
  grew by 108 KiB/h, below the investigation threshold. It is kept as a watch item
  ([benchmarks](../performance/benchmarks.md)).

## Not in scope

- arbitrary uploads or remote image pulls by callers;
- persistent or interactive sessions;
- distributed scheduling, GPUs or microVMs;
- public multi-tenant hosting.

The [product requirements](../architecture/prd.md) list these as out of scope.
