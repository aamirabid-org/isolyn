# Platform and backend compatibility

This page lists what has been verified for each platform and runtime, and how.
"Verified" means a recorded CI run or test run exercised it. A combination
marked "untested" may work but has no recorded evidence. "Refused" means Isolyn reports an
error rather than run it. Nothing falls back to running on the host.

## Runtimes by platform

| Platform | Wasmtime (WASI Preview 1) | gVisor (runsc, systrap) |
|---|---|---|
| Linux AMD64 | **Verified.** Standard and adversarial suites on every change, in disposable Debian 12 containers on Ubuntu 24.04 runners ([CI](../.github/workflows/ci.yml)) | **Verified** on Ubuntu 24.04 runners with Linux 7.0 kernels, runsc `20261207.3`, a root worker and delegated cgroup v2 ([native suite](GVISOR.md#native-verification), [evidence](SECURITY_VERIFICATION.md)) |
| Linux ARM64 | **Verified.** The same standard and adversarial suites as AMD64 | **Refused** (`UnsupportedHost`). Not verified, so it is not enabled. |
| macOS ARM64 | **Verified** for development. The standard library, CLI and HTTP tests pass on the maintainer's host. Not tested in CI. | **Refused** (`UnsupportedHost`) |
| macOS AMD64 | Untested | Refused |
| Windows | Untested. The gVisor module is not compiled on Windows. | Not available |

The gVisor runtime runs static Linux AMD64 ELF executables only. The Wasmtime
runtime runs WASI Preview 1 command modules only. The [execution
contract](EXECUTION_CONTRACT.md) gives each profile's exact capabilities and
limits.

## Requirements by runtime

**Wasmtime.** No privileges and no external software. It runs in the calling
process. Interruption is cooperative, and there is no hard limit on host RSS.
See the [threat model](THREAT_MODEL.md).

**gVisor.** The worker needs a dedicated Linux AMD64 host or VM, prepared by an operator:
- runs as root;
- has the pinned runsc release `20261207.3`, whose hashes Isolyn checks;
- has a root-owned runtime directory and a private scratch directory;
- has a cgroup v2 parent with the `cpu`, `memory` and `pids` controllers
  delegated.

Setup and verification are described in [GVISOR.md](GVISOR.md#operator-boundary).

## Building from source

| Item | Supported |
|---|---|
| Rust | 1.95 or later (`rust-version`). CI builds with 1.95.0, and tests with 1.100.1. |
| Crate features | Default: the library only. `cli`: adds the `isolyn` binary and the HTTP service. |
| Edition | 2024 |

## Prebuilt binaries

Release candidates are built by the [release workflow](../.github/workflows/release.yml).
Nothing has been published yet; publication requires owner approval.

| Archive | Built on | Runtimes in the binary | Status |
|---|---|---|---|
| `isolyn-VERSION-x86_64-unknown-linux-gnu.tar.gz` | Ubuntu 22.04 | Wasmtime. gVisor on a prepared host, from the same source the native suite verifies; this archive has not been run under gVisor. | Release candidate. Needs glibc 2.34 or later. The bundled example ran from the archive on the build runner ([run 48802212076](benchmarks/m6-release-candidate-48802212076.log)). |
| `isolyn-VERSION-aarch64-unknown-linux-gnu.tar.gz` | Ubuntu 22.04 ARM64 | Wasmtime (gVisor is refused) | Release candidate. Needs glibc 2.34 or later. The bundled example ran from the archive on the build runner (same run). |
| macOS | — | — | Not provided. Evaluated, but not a release blocker (O3). Build from source. |

Each archive contains:
- the binary;
- `LICENSE`, `README.md` and `CHANGELOG.md`;
- `THIRD_PARTY_LICENSES.txt`;
- a runnable echo example.

Each release also carries a CycloneDX SBOM per target and `SHA256SUMS`.
