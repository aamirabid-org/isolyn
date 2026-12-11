# Security

Isolyn is experimental. No version is supported for production use. It is not intended for hostile multi-tenant execution, and no independent security review has been carried out.

## Security model

Isolyn runs operator-registered workloads with explicit limits and denied capabilities. It fails closed: a backend that cannot meet a request's requirements rejects it, and nothing falls back to running on the host.

| Runtime | Boundary | Verified on | Main limits |
|---|---|---|---|
| Wasmtime (WASI Preview 1) | In-process WebAssembly. Shares the host process. | Linux AMD64 and ARM64, macOS ARM64 | Interruption is cooperative. There is no hard host RSS limit, and a native-code stall cannot be pre-empted. |
| gVisor (runsc, systrap) | User-space kernel in a fresh sandbox per execution, with cgroup v2 memory, CPU and PID limits | Linux AMD64, on a dedicated root-owned worker | Requires a trusted operator setup. Supervisor costs are outside the workload cgroup. ARM64 is unverified. |

The local HTTP service binds only to loopback and trusts local callers. It has no authentication, TLS or HTTP/2. It refuses requests carrying foreign `Host` headers, browser origins or non-JSON bodies.

The full model, with what each control is verified against, is in:

- [docs/security/threat-model.md](docs/security/threat-model.md)
- [docs/reference/execution-contract.md](docs/reference/execution-contract.md)
- [docs/reference/gvisor.md](docs/reference/gvisor.md)
- [docs/reference/api.md](docs/reference/api.md#local-exposure)

Run hostile or adversarial workloads only in disposable environments without credentials or production access.

## Supported versions

| Version | Supported |
|---|---|
| Latest 0.1.x release | Security fixes |
| Earlier releases and unreleased revisions | No |

Fixes are published as new 0.1.x releases. Revisions on `main` between releases are not supported.

## Reporting a vulnerability

Report suspected vulnerabilities through GitHub private vulnerability reporting: open the repository's **Security** tab and choose **Report a vulnerability**. This is the preferred channel.

If you cannot use GitHub, email security@isolyn.dev instead. Do not use a public issue, pull request or discussion.

Include:

- The affected version or revision.
- The runtime and platform.
- A minimal reproduction.
- The impact you observed.

Do not include real credentials or customer data. Do not test against systems you do not own.

A single maintainer handles reports. These are best-effort targets, not contractual guarantees:

- Acknowledgement within 7 days.
- An initial assessment within 14 days.
- Coordinated disclosure: a target of 90 days from the report for a fix and a published GitHub security advisory, or earlier once a fix is released. The reporter is credited unless they prefer otherwise.

Issues that rely on configurations the [threat model](docs/security/threat-model.md) excludes are treated as hardening requests. Those configurations include an untrusted operator or API caller, the service exposed beyond loopback (for example through a proxy), and an unverified backend such as gVisor on ARM64.

## Dependencies and runtimes

Wasmtime and runsc versions are pinned. The runsc release archive is pinned by SHA-512 in the native workflow, and CI actions and the build image are pinned by digest. Pinned `cargo-deny` and `cargo-audit` check the lock file for advisories, unmaintained or yanked crates, licenses and sources on every dependency change and weekly. The policy, the license resolutions and each check's results are in [docs/security/dependencies.md](docs/security/dependencies.md).
