<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/logo-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/logo-light.svg">
    <img alt="Isolyn" src="docs/assets/brand/logo-tile.svg" width="300">
  </picture>
</h1>

**One interface. Multiple runtimes.**

[Website](https://isolyn.dev) ·
[Documentation](https://isolyn.dev/docs/) ·
[Releases](https://github.com/aamirabid-org/isolyn/releases) ·
[crates.io](https://crates.io/crates/isolyn) ·
[Security](SECURITY.md)

Isolyn runs short-lived, operator-registered workloads with explicit limits
and denied-by-default capabilities. You call it from a Rust library, a CLI
or a loopback HTTP service. It runs each request on the runtime that can
meet it:
- **WebAssembly:** WASI Preview 1 modules on Wasmtime, in process.
- **Native Linux:** static executables in a fresh gVisor sandbox for every
  execution.

A request that no runtime can meet is refused rather than run with weaker
isolation.

> **⚠ Experimental.** Isolyn has not been independently security reviewed and
> is not intended for hostile multi-tenant production use. The Wasmtime runtime
> shares the host process, and gVisor needs a prepared Linux AMD64 worker. Read
> the [limitations](docs/guide/limitations.md), the [threat model](docs/security/threat-model.md)
> and [SECURITY.md](SECURITY.md) before relying on it.

![Isolyn architecture: the Rust library, CLI and HTTP service share one contract; the engine checks pinned artifacts, applies policy, admits work through a bounded pool and confirms cleanup; work runs on Wasmtime or in a fresh gVisor sandbox](docs/assets/architecture.svg)

## Use cases

Isolyn is for teams that run small custom functions inside their own
product, where each function must run with known limits and no access to the host:

| Use case | Example |
|---|---|
| Data transformation | Convert a customer's CSV upload to JSON, and reject input that does not parse |
| Validation and business rules | Check an order against tenant-specific rules |
| Workflow automation | Decide which follow-up actions an order event triggers; your application performs them |
| Bounded computation | Run a calculation whose memory and CPU use grow with the input, under fixed limits |
| Mixed formats | Run WebAssembly functions and native Linux executables behind one lifecycle, policy and result format |

The [evaluation guide](docs/guide/evaluation-guide.md) builds three of these as
example workloads and calls them from the CLI, HTTP, Python, Node.js and Rust.

Isolyn is a fit when:
- an operator decides which artifacts may run, and pins each one by SHA-256;
- each execution must start clean, with no state carried between calls;
- requests must never be able to raise limits or relax policy.

It is not a sandbox-as-a-service platform. It has no interactive sessions,
container images, file APIs, arbitrary uploads or remote execution.

## Install

| Method | Command | Notes |
|---|---|---|
| Prebuilt binary | Download from [GitHub releases](https://github.com/aamirabid-org/isolyn/releases) | Linux AMD64 and ARM64, glibc 2.34 or later. Each release has SHA-256 checksums, SBOMs and build provenance ([details](docs/guide/compatibility.md#prebuilt-binaries)). |
| crates.io | `cargo install isolyn --locked --features cli` | Compiles locally; needs Rust 1.95 or later |
| Source | See the quick start below | Rust 1.95 or later |

The library is the `isolyn` crate. The `cli` feature adds the binary.

## Quick start

You need Rust 1.95 or later. Nothing else is required for the Wasmtime
runtime. The first build compiles Wasmtime; on 2-vCPU GitHub-hosted runners it
took about 6.5 minutes on AMD64 and 3 minutes on ARM64
([measurement](docs/benchmarks/m6-install-verification-48821718316.log)).

```sh
git clone https://github.com/aamirabid-org/isolyn
cd isolyn
cargo build --release --locked --features cli
printf 'hello, isolyn' | target/release/isolyn run \
  --config docs/api/examples/isolyn.toml --workload echo
```

The result is one JSON document, abridged here:

```text
{"outcome":"succeeded","exit_code":0,"stdout_base64":"aGVsbG8sIGlzb2x5bg==",
 "decision":{"selected":"wasmtime",...},"elapsed_us":1579,...}
```

The [example configuration](docs/api/examples/isolyn.toml) registers one
module by digest. It allows a 3-second deadline, 64 MiB of memory and 64 KiB of
output, and denies network and host filesystem access. A request that asks
for more is refused before anything runs:

```sh
target/release/isolyn run --config docs/api/examples/isolyn.toml \
  --workload echo --runtime gvisor < /dev/null
# {"error":{"code":"no_eligible_runtime",...},...}   exit status 3
```

**Next steps:**
- **Serve over HTTP:** run `isolyn serve --config docs/api/examples/isolyn.toml`,
  then call it with [curl](docs/api/examples/curl.sh),
  [Python](docs/api/examples/client.py) or [Node.js](docs/api/examples/client.mjs).
- **Embed the library:** see [examples/embed.rs](examples/embed.rs).
- **Build your own workloads:** follow the
  [evaluation guide](docs/guide/evaluation-guide.md).
- **Run native executables under gVisor:** prepare a Linux AMD64 worker as
  described in [GVISOR.md](docs/reference/gvisor.md#operator-boundary).

## What it guarantees

Each guarantee is enforced per execution and verified by named tests, listed
in the [security verification matrix](docs/security/security-verification.md):

- **Deny by default.** No network, no host filesystem and no inherited
  environment unless the operator's policy allows it. A request can narrow
  policy but never widen it.
- **Pinned artifacts.** Workloads are registered by name and SHA-256 digest,
  and a mismatched artifact is rejected.
- **Limits.** Deadline, memory and output size are enforced. Output beyond
  the limit is cut off and reported as truncated.
- **Fail closed.** A runtime that cannot meet a request rejects it with a stable
  error code. Nothing falls back to the host.
- **Confirmed cleanup.** A result is final only after the sandbox is torn down.
  If cleanup fails, the result is `cleanup_failed`, which keeps the original
  outcome, and the worker is quarantined rather than reused.
- **Bounded admission.** The worker pool and queue are bounded, and excess
  work is refused with `queue_full` instead of being queued without limit.

**Security limitations:**
- The Wasmtime runtime shares the host process. Interruption is cooperative,
  and there is no hard limit on host memory. Use gVisor where a separate kernel
  boundary is needed.
- Native execution needs an operator-prepared root worker with the pinned
  runsc release.
- There is no independent security review yet.

The full list is in [LIMITATIONS.md](docs/guide/limitations.md).

## How it compares

The competitive evaluation compared Isolyn with Extism, nsjail and OpenSandbox
on GitHub-hosted runners
([full comparison](docs/performance/m5-competitive.md#49-positioning)):

- **Fresh gVisor execution.** About 96–120 ms per execution over HTTP. This
  was the fastest gVisor-based path measured, and within a few percent of
  calling runsc directly.
- **Fresh Wasm instances.** Median latency was lower than Extism's in every
  session. Isolyn's p95 and p99 tails were higher.
- **Footprint.** One binary and one configuration file, with about 12.5 MiB
  resident.

Isolyn is not faster in general: nsjail and every system's reused-instance
mode were faster. Its isolation boundaries differ from each competitor's, so
no claim of equal or greater security is made. Methods and raw data are in
[BENCHMARKS.md](docs/performance/benchmarks.md).

## Platforms

| Platform | Wasmtime | gVisor |
|---|---|---|
| Linux AMD64 | Verified | Verified (prepared root worker, runsc `20261207.3`) |
| Linux ARM64 | Verified | Refused |
| macOS ARM64 | Verified for development, from source | Refused |

Requirements and binary details are in
[COMPATIBILITY.md](docs/guide/compatibility.md).

## Documentation

| Start here | Then |
|---|---|
| [Getting started](docs/guide/getting-started.md): install 0.1.0 and run a first workload | [Integration examples](docs/guide/examples.md): agent tools, a Rust plugin host and a job worker |
| [Troubleshooting](docs/guide/troubleshooting.md): error messages and what to do | [Reproducing the benchmarks](docs/performance/reproduce.md) |
| [Evaluation guide](docs/guide/evaluation-guide.md): a hands-on tour | [Execution contract](docs/reference/execution-contract.md): what a request can ask for |
| [CLI and HTTP API](docs/reference/api.md) | [Architecture](docs/architecture/architecture.md) |
| [Limitations](docs/guide/limitations.md) | [Threat model](docs/security/threat-model.md) and [security verification](docs/security/security-verification.md) |
| [Compatibility](docs/guide/compatibility.md) | [Benchmarks](docs/performance/benchmarks.md) |

Everything else, including the roadmap and the development records, is in the
[documentation index](docs/README.md). The same documentation is published at
[isolyn.dev/docs](https://isolyn.dev/docs/).

## Contributing and community

- **Contributing:** [CONTRIBUTING.md](CONTRIBUTING.md) covers building, the
  test tiers and how evidence is recorded.
- **Code of conduct:** the project follows the
  [Contributor Covenant](CODE_OF_CONDUCT.md).
- **Questions and bugs:** see [SUPPORT.md](SUPPORT.md).
- **Vulnerabilities:** report them privately, as described in
  [SECURITY.md](SECURITY.md). Do not open a public issue.
- **Changes:** see the [changelog](CHANGELOG.md). Isolyn is pre-1.0, so a 0.y
  release may change the Rust API.

The software is licensed under [Apache-2.0](LICENSE). The Isolyn name and logo
are covered by the separate [brand licence](BRAND_LICENSE.md).
