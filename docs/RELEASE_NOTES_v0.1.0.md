# Isolyn 0.1.0 release notes

The published body of the [GitHub release](https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.0), copied on 2026-12-12 after the crates.io line was updated. The release was published as a pre-release on 2026-12-11 after owner review. The release itself is the canonical copy.

---

Isolyn runs short-lived, operator-registered workloads under explicit limits
and denied-by-default capabilities:
- WASI Preview 1 modules on Wasmtime;
- static Linux executables in a fresh gVisor sandbox for every execution.

It can be used as a Rust library, a CLI or a loopback HTTP service.

Documentation: <https://isolyn.dev>

> **Experimental.** Isolyn has not been independently security reviewed and is
> not intended for hostile multi-tenant production use. Read the
> [limitations](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/docs/LIMITATIONS.md)
> before relying on it.

## What is in this release

- Workloads are registered by name and pinned by SHA-256.
- Policy denies network, host filesystem and environment access by default. A request can narrow the policy but never widen it.
- A request that no runtime can meet is refused with a stable error code. It never runs with weaker isolation.
- Every execution has a deadline, a memory limit and an output limit. How they are enforced depends on the runtime:
  - **Wasmtime** runs in the Isolyn process. The memory limit bounds the guest's linear memory (at most 64 MiB), not the host process's memory. Interruption is cooperative, so synchronous host or operating-system work can overrun a deadline.
  - **gVisor** enforces memory through the workload's own cgroup and stops the sandbox from outside on deadline or cancellation.
  - Output: at most 64 KiB of stdout and stderr is kept; the rest is discarded and each stream reports truncation.
- A result is returned only after the execution has been stopped and cleaned up. If cleanup cannot be confirmed, the result is an infrastructure error, `cleanup_failed`, that keeps the original outcome. The worker is then retired and its capacity stays reserved, so later requests may be refused, until the operator fixes the host and restarts the engine.
- Admission is bounded, and excess work is refused with `queue_full`.
- The library, the CLI and the HTTP service (`/v1` routes, published JSON schema) return the same results and errors.

The full list is in the [changelog](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/CHANGELOG.md).

## Platforms

| | Wasmtime | gVisor |
|---|---|---|
| Linux AMD64 | Verified; binary attached | Verified on a prepared root worker with runsc `20261207.3` |
| Linux ARM64 | Verified; binary attached | Refused: not supported |
| macOS ARM64 | Build from source, for development | Refused: not supported |

The binaries need glibc 2.34 or later. They were verified on Ubuntu 22.04 and 24.04.

## Install

From a release archive. First download the archive for your platform and `SHA256SUMS` from this release, then check and run it:

```sh
VERSION=0.1.0
TARGET=x86_64-unknown-linux-gnu   # or aarch64-unknown-linux-gnu
BASE=https://github.com/aamirabid-org/isolyn/releases/download/v$VERSION
curl -fsSLO "$BASE/isolyn-$VERSION-$TARGET.tar.gz"
curl -fsSLO "$BASE/SHA256SUMS"
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf isolyn-$VERSION-$TARGET.tar.gz
cd isolyn-$VERSION-$TARGET
printf 'hello' | ./isolyn run --config examples/isolyn.toml --workload echo
```

Build provenance for the two archives can be checked with the GitHub CLI, from the directory where you downloaded the archive. The SBOMs, notices and `SHA256SUMS` are covered by the checksums, not by a separate attestation.

```sh
gh attestation verify isolyn-$VERSION-$TARGET.tar.gz --repo aamirabid-org/isolyn --source-ref refs/tags/v0.1.0
```

From [crates.io](https://crates.io/crates/isolyn/0.1.0), which compiles locally with Rust 1.95 or later. API documentation is on [docs.rs](https://docs.rs/isolyn/0.1.0).

```sh
cargo install isolyn --version 0.1.0 --locked --features cli
```

## Attached files

| File | Contents |
|---|---|
| `isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz` | Linux AMD64 binary, licence, README, changelog, third-party notices and an example configuration |
| `isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz` | The same for Linux ARM64 |
| `isolyn-0.1.0-*.cdx.json` | A CycloneDX 1.5 SBOM for each target |
| `THIRD_PARTY_LICENSES.txt` | Licences of every compiled dependency |
| `SHA256SUMS` | SHA-256 checksums of every file above |

## Evidence

Every guarantee above is mapped to named tests in the
[security verification matrix](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/docs/SECURITY_VERIFICATION.md).
The [benchmarks](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/docs/BENCHMARKS.md)
record each runner, method and raw result.

Release verification on `e58625db42ca70c1e32530b60c5d4aa2b1941790`, the commit tagged `v0.1.0`:

| Check | Run | Result |
|---|---|---|
| Linux CI: standard and adversarial suites on AMD64 and ARM64; minimum Rust 1.95; packaged crate and publish dry run; matched-echo benchmark; examples | [48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880) | Passed |
| Native gVisor suite: cancellation, cleanup fault injection, worker quarantine, memory, PID and CPU limits, isolation checks, HTTP service | [48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966) | 17 native and 4 service tests passed |
| Dependency policy (cargo-deny, cargo-audit) | [48844189844](https://github.com/aamirabid-org/isolyn/actions/runs/48844189844) | Passed |
| Documentation build and link check | [48844195296](https://github.com/aamirabid-org/isolyn/actions/runs/48844195296) | Passed |
| Release files built from the tag, with build provenance | [48845756933](https://github.com/aamirabid-org/isolyn/actions/runs/48845756933) | Passed |
| Installation from these files and from the packaged crate on Ubuntu 22.04 and 24.04, AMD64 and ARM64 | [48846694220](https://github.com/aamirabid-org/isolyn/actions/runs/48846694220) | 8 of 8 passed |

SHA-256 checksums:

```
92ca3277e886fb88bb0cf6ce21ccb93b3be6d8805f0e763412c870ac64a5257c  isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz
da3e60f15c4b7588d42e595e1e9bea9e8901b5dc2a4293222ec1e9cd9fc12852  isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz
115bbc3792db1665ed3896ecf98194b053d82cc95ec457880d6738e362d5936c  isolyn-0.1.0-x86_64-unknown-linux-gnu.cdx.json
a05cb713ed09f3537a5eea612db3bfd5ce9a5ed6b6d3014605a3972a1a2d15d2  isolyn-0.1.0-aarch64-unknown-linux-gnu.cdx.json
d4d00780559cb26bf3a6d08de950e687353f47267fa35413b9c4a95063271bd4  THIRD_PARTY_LICENSES.txt
```

### Performance, with its limits

Measured once, in run 48843753880 and run 48844182966, on a GitHub-hosted 4 vCPU AMD EPYC 9V74 runner. Numbers from other runners, including earlier 2 vCPU runs, are not directly comparable.

- WASI echo, warm execution through Isolyn compared with calling Wasmtime directly: p50 122.3 µs and 121.9 µs.
- Static Linux echo in a fresh gVisor sandbox: median 88.8 ms through Isolyn and 87.3 ms calling runsc directly, over 12 sandboxes.

These compare Isolyn with the runtime it wraps. They are not a comparison with other isolation tools or models.

## Reporting vulnerabilities

Report vulnerabilities privately, as described in
[SECURITY.md](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/SECURITY.md).

