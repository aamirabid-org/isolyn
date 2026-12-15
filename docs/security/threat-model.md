# Threat model

Treat guest artifacts and input as untrusted. Trust the host operator, kernel, selected runtime, artifact registry and service configuration. The first release assumes a dedicated development host and trusted API callers. It is not a public hostile multi-tenant service.

| Threat | Required control and test |
|---|---|
| Host file or secret access | No inherited environment, host mounts or ambient credentials; fixture attempts forbidden access |
| Network exfiltration | No network capability; test outbound access and local endpoints |
| CPU exhaustion | Deadline and interruption; test nonterminating guest |
| Memory/output exhaustion | Guest memory, bounded streams, host admission; test excessive allocation and output |
| Policy bypass | Operator policy cannot be relaxed by request; test explicit backend override and unsupported options |
| Residual state | Fresh execution state and cleanup; test sequential runs and cancellation |
| Runtime failure | Fail closed; never run guest on host as fallback |
| Artifact substitution | Resolve immutable digest and validate type; reject mismatches |

Sandbox escapes, side channels, kernel/runtime vulnerabilities and host-level denial of service remain residual risks. Wasmtime in-process execution shares a host process; it is not equivalent to a VM boundary. gVisor is not a VM guarantee either. Do not describe them as interchangeable security levels.

Use disposable Linux test environments without credentials. Review dependencies and upstream security advisories before releases. Document supported runtime versions and patch policy. Independent security review is required before production hostile multi-tenant claims.


## Verified M2 boundaries

| Area | Evidence and limits |
|---|---|
| Artifact and request admission | Both executors check digest, format and profile before execution. Native accepts static Linux AMD64 ELF and generates its own OCI configuration. There is no caller-supplied container spec, mount, runtime command or host fallback. |
| Runtime privileges | The operator controls the root worker, pinned runtime files and delegated cgroup. gVisor uses systrap and a read-only workload root. The test worker runs in a private network namespace with a clean environment. |
| Host filesystem and network | Wasmtime denies sockets and preopens. gVisor has no host mounts or external networking in its configured profile and allows sandbox-local loopback. The native fixture verified host file denial and outbound TCP denial to worker-reachable loopback and non-loopback endpoints inside the disposable network namespace. Internet routes and public services were outside the test. A request for total network denial is rejected by the native executor. |
| Resource accounting and interruption | Wasmtime limits guest linear memory and interrupts cooperatively. gVisor checks host cgroup memory, zero swap, CPU and PID controls. The native suite exercised memory enforcement with a cgroup OOM and checked active deadlines and cancellation. CPU and PID ceilings were verified by readback. |
| Cleanup and failure | Native returns only after verified runtime and cgroup removal and unmounted scratch, or reports an explicit failure and quarantines the executor. An uninterruptible host operation can delay termination confirmation. |
| Unmeasured guarantees | The native workload cgroup excludes the worker and trusted ancillary processes. The hosted verifier has a separate service-wide cap. M2 does not provide shared admission, a hard Wasmtime host RSS limit, or a production multi-tenant security assurance. |

[M1 security review](m1-security.md) · [Native verification record](../reference/gvisor.md#passing-hosted-verification)

## Managed execution

The managed registry accepts only operator-defined bindings to prepared artifact digests. An explicit runtime request goes through the same policy and capability checks as automatic selection. Sandbox-local networking requires operator opt-in, and host filesystem access is denied. The selector exposes reason codes without including guest input or output.

The bounded queue and worker pool limit retained requests and in-flight executions per engine. They do not cap memory owned by callers before submission, trusted runtime supervisor costs or resource use from separate engine instances. Queued work retains its selected runtime and original deadline. Unconfirmed cleanup removes the executor from admission and keeps its capacity charged within that engine process. The accounting is held in memory and is not durable: a restarted engine starts with no charged capacity and does not inspect the host, so a restart neither recovers nor confirms cleanup.

The M3 native acceptance run exercised the workload cgroup under load on hosted AMD64. With about three CPUs of demand, consumption stayed at the one-CPU quota and every period in a one-second window was throttled. Host forks into an active guest's cgroup stopped at 128 tasks with `EAGAIN`. Two simultaneous guests ran in separate cgroups. Cancelling one left the other running, and both workers were reused cleanly. An injected cleanup failure retired the worker and kept its capacity charged. [M3 acceptance verification](../reference/gvisor.md#m3-acceptance-verification)

The PID cap bounds host tasks, including gVisor's own sandbox processes. It is not a guest-visible process limit, and the native profile does not declare one. Native concurrent throughput, native ARM64 and saturation from multiple engine instances are unmeasured. The verified native profile still requires a dedicated root worker, and production hostile multi-tenant use still requires independent security review.

## M5 verification

Every threat row, including the managed-execution and local-service threats, maps to named tests and CI evidence in the [security verification matrix](security-verification.md). A CI check fails if the matrix names a missing test, or if a row has neither a test nor an accepted limitation. M5 added:

- Seeded randomized tests for selection, requests, configuration and admission races.
- Raw-socket HTTP tests.
- Probes of the native guest's own view of identity, mounts, environment and signals.
- Disconnects swept across native sandbox startup.
- Cleanup fault injection for each cleanup step the launcher confirms: a failed runtime delete, a workload cgroup that cannot be removed, a scratch mount that remains, and a scratch directory that cannot be removed.

Each injected fault kept the original outcome, retired only the affected worker, kept its capacity charged, and was reported by health while the other worker kept serving.

The competitor comparison does not change this model. Its results are reported per isolation class. No comparison establishes that Isolyn is more secure than another system. [Competitive comparison](../performance/m5-competitive.md)

## Local service

The M4 service trusts local callers and has no authentication. Its controls target untrusted web content and other processes that can reach loopback, and resource exhaustion through the transport.

| Threat | Control and test |
|---|---|
| Remote exposure | The service binds only to loopback addresses and refuses others in the configuration or `--listen`. Tested for `0.0.0.0` and `[::]`. |
| DNS rebinding | `Host` must name the listener, exactly once, and absolute-form request targets are refused. Tested with a foreign host, a wrong port, duplicate and missing `Host`, and HTTP/1.0 without `Host`. |
| Cross-site requests from a browser | Requests carrying `Origin`, or a `Sec-Fetch-Site` value other than `none`, are refused. `POST` bodies must be `application/json`, which browsers cannot send cross-origin without a CORS preflight. Responses carry no CORS headers. Tested for `Origin`, `null` origin, cross-site and same-origin fetch metadata, form and text content types. |
| Transport resource exhaustion | Header size, header read time, idle keep-alive time, body read time, body size and open connections are bounded. Body limits include base64 expansion. Tested for each bound, including chunked bodies. |
| Hidden queueing | The service holds at most `max_in_flight + max_queued` executions and rejects the rest immediately. Tested with one running and one queued request, the deadline expiring while queued, and saturation. |
| Abandoned work | A client disconnect cancels the execution through the engine's token. Capacity returns only after cleanup. Tested with Wasmtime locally and in CI, and with gVisor on the native worker. |
| Startup exhaustion | Configuration size, worker counts, artifact sizes and prepared bytes across workers are bounded before artifacts are read. Digests are checked before workers are created. |
| Data in logs | Logs carry identifiers, codes and timings only. Tested by searching the log for guest input and its base64 form. |

A local process can still use the API to run any registered workload within operator limits, and can fill the service's capacity. A pipelining client is not detected as disconnected until its deadline. HTTP/2, TLS and authentication are out of scope for M4.

The [security verification matrix](security-verification.md) maps each threat to its controls, implementation, tests, evidence and residual risk.
