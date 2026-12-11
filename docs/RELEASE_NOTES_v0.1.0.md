# Isolyn 0.1.0 release notes (draft for G2)

Draft text for the body of the GitHub release. It is not published, and it changes only with the owner's approval at G2 and G3.

---

Isolyn runs short-lived, operator-registered workloads under explicit limits
and denied-by-default capabilities:
- WASI Preview 1 modules on Wasmtime;
- static Linux executables in a fresh gVisor sandbox for every execution.

It can be used as a Rust library, a CLI or a loopback HTTP service.

> **Experimental.** Isolyn has not been independently security reviewed and is
> not intended for hostile multi-tenant production use. Read the
> [limitations](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/docs/LIMITATIONS.md)
> before relying on it.

## What is in this release

- Workloads are registered by name and pinned by SHA-256.
- Policy denies network, host filesystem and environment access by default. A request can narrow the policy but never widen it.
- A request that no runtime can meet is refused with a stable error code. It never runs with weaker isolation.
- Deadline, memory and output limits are enforced.
- A result is final only after teardown is confirmed. A worker that fails cleanup is quarantined.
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

From a release archive (`VERSION=0.1.0`, `TARGET=x86_64-unknown-linux-gnu` or `aarch64-unknown-linux-gnu`):

```sh
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf isolyn-$VERSION-$TARGET.tar.gz
cd isolyn-$VERSION-$TARGET
printf 'hello' | ./isolyn run --config examples/isolyn.toml --workload echo
```

Build provenance can be checked with the GitHub CLI:

```sh
gh attestation verify isolyn-$VERSION-$TARGET.tar.gz --repo aamirabid-org/isolyn
```

From crates.io, which compiles locally with Rust 1.95 or later:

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

Release verification on `46f25c5`:

| Check | Run |
|---|---|
| Linux CI: standard and adversarial suites on AMD64 and ARM64; minimum Rust; packaged crate | [48819523840](https://github.com/aamirabid-org/isolyn/actions/runs/48819523840) |
| Native gVisor suite: 17 native and 4 native service tests | [48819530941](https://github.com/aamirabid-org/isolyn/actions/runs/48819530941) |
| Release candidate build | [48819539037](https://github.com/aamirabid-org/isolyn/actions/runs/48819539037) |
| Clean-environment installation on Ubuntu 22.04 and 24.04, AMD64 and ARM64 | [48821718316](https://github.com/aamirabid-org/isolyn/actions/runs/48821718316) |
| Build of these release files from the tag, with provenance | Added at publication (step 7 of the G2 sequence) |

## Reporting vulnerabilities

Report vulnerabilities privately, as described in
[SECURITY.md](https://github.com/aamirabid-org/isolyn/blob/v0.1.0/SECURITY.md).
