# Security

Isolyn is experimental and has no released version. No version is supported for production use. It is not intended for hostile multi-tenant execution, and no independent security review has been carried out.

## Security model

Isolyn runs operator-registered workloads with explicit limits and denied capabilities. It fails closed: a backend that cannot meet a request's requirements rejects it, and nothing falls back to running on the host.

| Runtime | Boundary | Verified on | Main limits |
|---|---|---|---|
| Wasmtime (WASI Preview 1) | In-process WebAssembly. Shares the host process. | Linux AMD64 and ARM64, macOS ARM64 | Interruption is cooperative. There is no hard host RSS limit, and a native-code stall cannot be pre-empted. |
| gVisor (runsc, systrap) | User-space kernel in a fresh sandbox per execution, with cgroup v2 memory, CPU and PID limits | Linux AMD64, on a dedicated root-owned worker | Requires a trusted operator setup. Supervisor costs are outside the workload cgroup. ARM64 is unverified. |

The local HTTP service binds only to loopback and trusts local callers. It has no authentication, TLS or HTTP/2. It refuses requests carrying foreign `Host` headers, browser origins or non-JSON bodies.

The full model, with what each control is verified against, is in:

- [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md)
- [docs/EXECUTION_CONTRACT.md](docs/EXECUTION_CONTRACT.md)
- [docs/GVISOR.md](docs/GVISOR.md)
- [docs/API.md](docs/API.md#local-exposure)

Run hostile or adversarial workloads only in disposable environments without credentials or production access.

## Reporting a vulnerability

Report suspected vulnerabilities privately to the maintainer, not in a public issue, pull request or discussion. The repository is currently private. Private vulnerability reporting will be enabled before the repository or any release becomes public, and this section will then name that channel.

Include:

- The affected revision.
- The runtime and platform.
- A minimal reproduction.
- The impact you observed.

Do not include real credentials, customer data or exploit code against systems you do not own.

Response targets, the supported-version policy and the disclosure timeline will be published with the first release. Until then, handling is best effort by a single maintainer.

## Dependencies and runtimes

Wasmtime and runsc versions are pinned. The runsc release archive is pinned by SHA-512 in the native workflow, and CI actions and the build image are pinned by digest. Pinned `cargo-deny` and `cargo-audit` check the lock file for advisories, unmaintained or yanked crates, licenses and sources on every dependency change and weekly. The policy, the license resolutions and each check's results are in [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md).
