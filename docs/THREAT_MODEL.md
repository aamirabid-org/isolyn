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
