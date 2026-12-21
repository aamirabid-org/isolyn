# Platform and backend compatibility

This page lists what has been verified for each platform and runtime, and how.
"Verified" means a recorded CI run or test run exercised it. A combination
marked "untested" may work but has no recorded evidence. "Refused" means Isolyn reports an
error rather than run it. Nothing falls back to running on the host.

## Runtimes by platform

| Platform | Wasmtime (WASI Preview 1) | gVisor (runsc, systrap) |
|---|---|---|
| Linux AMD64 | **Verified.** Standard and adversarial suites on every change, in disposable Debian 12 containers on Ubuntu 24.04 runners ([CI](../../.github/workflows/ci.yml)) | **Verified** on Ubuntu 24.04 runners with Linux 7.0 kernels, runsc `20261207.3`, a root worker and delegated cgroup v2 ([native suite](../reference/gvisor.md#native-verification), [evidence](../security/security-verification.md)) |
| Linux ARM64 | **Verified.** The same standard and adversarial suites as AMD64 | **Refused** (`UnsupportedHost`). Not verified, so it is not enabled. |
| macOS ARM64 | **Verified** for development. The standard library, CLI and HTTP tests pass on the maintainer's host. Not tested in CI. | **Refused** (`UnsupportedHost`) |
| macOS AMD64 | Untested | Refused |
| Windows | Untested. The gVisor module is not compiled on Windows. | Not available |

The gVisor runtime runs static Linux AMD64 ELF executables only. The Wasmtime
runtime runs WASI Preview 1 command modules only. The [execution
contract](../reference/execution-contract.md) gives each profile's exact capabilities and
limits.

## Requirements by runtime

**Wasmtime.** No privileges and no external software. It runs in the calling
process. Interruption is cooperative, and there is no hard limit on host RSS.
See the [threat model](../security/threat-model.md).

**gVisor.** The worker needs a dedicated Linux AMD64 host or VM, prepared by an operator:
- runs as root;
- has the pinned runsc release `20261207.3`, whose hashes Isolyn checks;
- has a root-owned runtime directory and a private scratch directory;
- has a cgroup v2 parent with the `cpu`, `memory` and `pids` controllers
  delegated.

Setup and verification are described in [GVISOR.md](../reference/gvisor.md#operator-boundary).

## Building from source

| Item | Supported |
|---|---|
| Rust | 1.95 or later (`rust-version`). CI builds with 1.95.0, and tests with 1.100.1. |
| Crate features | Default: the library only. `cli`: adds the `isolyn` binary and the HTTP service. |
| Edition | 2024 |

## Prebuilt binaries

Isolyn 0.1.1 is publicly available as an **experimental pre-release**. It has not been independently reviewed, and its API, configuration and result format may change.
- The archives are on the [GitHub pre-release `v0.1.1`](https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.1), published on 2026-12-21. They were built from commit `73255cd` by the [release workflow](../../.github/workflows/release.yml), with build provenance attested.
- The crate is on [crates.io as `isolyn` 0.1.1](https://crates.io/crates/isolyn/0.1.1).

0.1.1 is a security maintenance release: it updates Wasmtime from 48.0.11 to 48.0.12 and changes nothing else in the engine ([changelog](../../CHANGELOG.md#011), [maintenance record](../records/m7/M7_SECURITY_MAINTENANCE_0.1.1.md)). Before publication, its release archives, SBOMs, provenance and the native gVisor suite were verified on the release revision; the record lists the runs. Verification of the published release from its public endpoints is recorded there as well.

0.1.0 remains available ([GitHub pre-release `v0.1.0`](https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.0), built from `e58625d`; [crates.io](https://crates.io/crates/isolyn/0.1.0)), but `cargo audit` reports it as affected by the Wasmtime 48.0.11 advisories; use 0.1.1. 0.1.0 was verified from its public endpoints in run 48861601019 ([evidence](../benchmarks/m6-published-verification-48861601019.log), [M6 acceptance](../records/m6/M6_ACCEPTANCE.md)) and again at M7 L3 with the integration examples in run 49317608463 ([evidence](../benchmarks/m7-l3-published-49317608463.log)).

| Archive | Built on | Runtimes in the binary | Verified |
|---|---|---|---|
| `isolyn-0.1.1-x86_64-unknown-linux-gnu.tar.gz` | Ubuntu 22.04 | Wasmtime. gVisor on a prepared host (see [gVisor](../reference/gvisor.md)). The native suite verifies gVisor on binaries built from the same source; it passed on the release revision in [run 50803859477](https://github.com/aamirabid-org/isolyn/actions/runs/50803859477). Neither the native suite nor the E3 example has been run with the published archive's binary. (The published 0.1.0 binary ran E3 under gVisor in [run 49359663789](https://github.com/aamirabid-org/isolyn/actions/runs/49359663789).) | Needs glibc 2.34 or later. Checksums, provenance and the bundled example on fresh Ubuntu 22.04 and 24.04 runners. |
| `isolyn-0.1.1-aarch64-unknown-linux-gnu.tar.gz` | Ubuntu 22.04 ARM64 | Wasmtime only; gVisor is refused | Needs glibc 2.34 or later. Verified the same way on fresh Ubuntu 22.04 and 24.04 ARM64 runners. |
| macOS | Not built | None | Not provided; build from source. See the evaluation below. |

Each archive contains:
- the binary;
- `LICENSE`, `README.md` and `CHANGELOG.md`;
- `THIRD_PARTY_LICENSES.txt`;
- a runnable echo example.

Each release also carries a CycloneDX SBOM per target and `SHA256SUMS`.

### macOS evaluation (O3)

Evaluated on 2026-12-11; macOS binaries are not a release blocker.

| Question | Finding |
|---|---|
| Does it build and run? | Yes, on macOS ARM64. `cargo build --release --features cli` and the README quick start succeed on the maintainer's host, and the standard tests pass. |
| Which runtimes? | Wasmtime only; gVisor is refused on macOS. |
| CI evidence | None. macOS runners bill Actions minutes at a multiple of Linux, so no macOS job runs under the $0 budget. |
| Distribution | Unsigned binaries downloaded from the web are quarantined by Gatekeeper. A usable macOS binary needs Developer ID signing and notarisation, which needs a paid Apple developer account. That is not approved. |

**Decision (G1, 2026-12-11):** macOS binaries and paid Apple signing are deferred. Building from source on macOS remains documented for development, with Wasmtime only.
