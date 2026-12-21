<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/logo-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/assets/brand/logo-light.svg">
    <img alt="Isolyn" src="docs/assets/brand/logo-tile.svg" width="300">
  </picture>
</h1>

**One interface. Multiple runtimes.**

[![Linux verification](https://github.com/aamirabid-org/isolyn/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/aamirabid-org/isolyn/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/isolyn)](https://crates.io/crates/isolyn)
[![docs.rs](https://img.shields.io/docsrs/isolyn)](https://docs.rs/isolyn)
[![License: Apache-2.0](https://img.shields.io/crates/l/isolyn)](LICENSE)

A lightweight, policy-driven execution engine for short-lived WebAssembly and
isolated Linux workloads.

[Website](https://isolyn.dev) ·
[Documentation](https://isolyn.dev/docs/) ·
[Quick start](#quick-start) ·
[Examples](#examples) ·
[Releases](https://github.com/aamirabid-org/isolyn/releases) ·
[Benchmarks](https://isolyn.dev/performance/)

> **Experimental.** Isolyn 0.1.1 is a pre-release. It has not been
> independently security reviewed and is not intended for hostile multi-tenant
> production use. Read the [limitations](docs/guide/limitations.md) and the
> [threat model](docs/security/threat-model.md) before relying on it.

## Why Isolyn

Products that run small custom functions often need more than one kind of
sandbox. A data transformation fits in a WebAssembly module; a native Linux
tool needs a separate kernel boundary. Integrating each runtime directly
means writing artifact checks, deadlines, memory and output limits, admission,
teardown and result mapping once per runtime, and keeping them consistent.

Isolyn puts one execution contract in front of two runtimes: Wasmtime for
WASI modules and gVisor for static Linux executables. An operator registers
each workload by SHA-256 digest and sets the policy and resource ceilings. A
request names a workload and states what it needs. Isolyn runs it on a
runtime that can meet every requirement, or refuses it with a stable error
code. It never falls back to a weaker runtime or to the host. Every runtime
returns the same result, and a worker's capacity is released only after its
cleanup is confirmed.

Isolyn is meant for developers and operators who run a fixed set of approved
workloads on untrusted input inside their own product: tool calls for an
agent framework, plugins in an application, or short backend jobs. It is not
a container orchestrator, a distributed scheduler, a remote code execution
service, or a place to run arbitrary container images or code that a model
writes. It uses Wasmtime and gVisor and does not replace them. Calling a
runtime directly gives you more control and avoids Isolyn's overhead.

## How it works

![Isolyn architecture. The Rust library, the CLI and the loopback HTTP service share one contract. The engine checks pinned artifacts, applies deny-by-default policy and selects a runtime, admits work through a bounded worker pool, and returns a result only after cleanup is confirmed. Work runs on Wasmtime in process, or in a fresh gVisor sandbox per execution on Linux AMD64. Nothing falls back to host execution.](docs/assets/architecture.svg)

The Rust library, the `isolyn` CLI and the local HTTP service are three front
ends to one engine, with the same requests, results and error codes.

1. **Register.** Artifacts are pinned by name and SHA-256 and checked before
   they are compiled or run. A changed artifact is refused.
2. **Select.** Guests get no access to host files, no inherited environment
   and no external network. Wasmtime gives no preopened directories; gVisor
   gives a read-only root that Isolyn generates, with no host mounts. The only
   network an operator can allow is loopback inside a gVisor sandbox, which
   cannot reach the host or any other network. A request can narrow the
   policy but never widen it. Runtimes are tried in the operator's order, and
   the result records why each one was or was not chosen.
3. **Admit.** A fixed worker pool and a bounded queue. When both are full, the
   request is refused at once with `queue_full`.
4. **Run and confirm.** Deadline, memory and output limits are enforced as
   each runtime allows. Cancellation and deadlines end the execution with
   their own outcomes. The result is final only after teardown.

If cleanup cannot be confirmed, the result reports outcome
`infrastructure_error` with error code `cleanup_failed`, and
`original_outcome` keeps what the execution did, such as `timed_out`. The
worker is retired, and its admission slot stays charged while that engine
runs. This accounting is held in memory: a restarted engine starts with no
charged slots and does not inspect the host, so check the host before
restarting
([troubleshooting](docs/guide/troubleshooting.md#cleanup_failed-and-degraded-health)).

## Runtimes

The two runtimes have different isolation boundaries and enforce limits
differently. A request that needs a guarantee a runtime cannot give is never
sent to that runtime.

| Property | Wasmtime | gVisor |
|---|---|---|
| Workloads | WASI Preview 1 command modules | Operator-registered static, non-PIE Linux AMD64 executables |
| Isolation | In process, with a fresh instance for each execution | A fresh gVisor sandbox for each execution, from OCI bundles that Isolyn generates and requests cannot change |
| Limits | Deadline, guest linear memory, output size | Deadline, cgroup v2 memory, CPU and task limits with zero swap, output size |
| Network and files | No sockets, no preopened directories | Read-only generated root, no host mounts; sandbox-local loopback only, if the operator opts in |
| Platforms | Linux AMD64 and ARM64; macOS ARM64 for development | Linux AMD64 only, on an operator-prepared root worker with the pinned runsc `20261207.3` |
| Caveats | Shares the host process. Interruption is cooperative, so native host work can overrun a deadline, and there is no hard limit on host memory. | Needs delegated cgroup v2 and an operator-managed host. Runs no container images and no dynamically linked programs. |

## Examples

Three complete integrations run in CI against the published 0.1.0 release.
Each README explains the problem, the commands, the expected results and what
the example does not show.

| Example | What it shows | Interface and runtime |
|---|---|---|
| [E1: tools for AI agents](examples/agent-tools/README.md) | An agent loop calls operator-registered tools on untrusted input, with deadlines, output limits and a policy refusal for a tool that asks for the network. It does not run code that a model writes. | Local HTTP API with a Python client; Wasmtime |
| [E2: plugins in a Rust application](examples/plugin-host/README.md) | A Rust host runs operator-approved plugins on untrusted documents. It refuses a tampered plugin and shows limits, cancellation and bounded concurrency. | Rust library (`isolyn = "=0.1.0"`); Wasmtime |
| [E3: mixed-runtime backend jobs](examples/job-worker/README.md) | A queue worker runs WebAssembly and native Linux jobs through one service, chooses the runtime by requirement and requeues on `queue_full`. | Local HTTP API with a Python worker; Wasmtime, plus gVisor on a prepared host |

The [integration examples guide](docs/guide/examples.md) compares them and
lists where each one is verified. Other uses, such as CSV conversion,
tenant-specific validation rules or bounded calculations, are covered by the
[evaluation guide](docs/guide/evaluation-guide.md), which builds example
workloads and calls them from the CLI, HTTP, Python, Node.js and Rust.

## Install

| Method | Platforms | Notes |
|---|---|---|
| [Release archive](docs/guide/getting-started.md#2a-release-archive-linux) | Linux AMD64 and ARM64, glibc 2.34 or later | The binary and an example configuration. Each release has SHA-256 checksums, SBOMs and build provenance attestations ([verifying a release](docs/guide/compatibility.md#prebuilt-binaries)). |
| `cargo install isolyn --version 0.1.1 --locked --features cli` | Linux, macOS | Builds locally with Rust 1.95 or later. The `cli` feature adds the binary. |
| `cargo add isolyn@=0.1.1` | Linux, macOS | The Rust library. |
| From source | Linux, macOS | `cargo build --release --locked --features cli` builds the current `main` branch, which may differ from 0.1.1. |

There is no macOS binary. On macOS, install from crates.io; Wasmtime works
there and gVisor is refused.

## Quick start

These commands install 0.1.1 from crates.io and run the example WebAssembly
module. They are the commands in
[getting started](docs/guide/getting-started.md#2b-cratesio), which CI runs
against the published crate. The first build compiles Wasmtime and takes a few
minutes.

```sh
cargo install isolyn --version 0.1.1 --locked --features cli
mkdir -p isolyn-start && cd isolyn-start
base=https://raw.githubusercontent.com/aamirabid-org/isolyn/v0.1.0/docs/api/examples
curl -fsSLO "$base/isolyn.toml"
curl -fsSLO "$base/echo.wasm"
isolyn check --config isolyn.toml
printf 'hello' | isolyn run --config isolyn.toml --workload echo
```

The result is one JSON document, abridged here:

```text
{"outcome":"succeeded","exit_code":0,"stdout_base64":"aGVsbG8=",
 "decision":{"selected":"wasmtime",...},...}
```

The configuration pins `echo.wasm` by digest, allows a 3-second deadline,
64 MiB of memory and 64 KiB of output, and denies network and host filesystem
access. A request for a runtime the policy does not allow is refused before
anything runs:

```sh
isolyn run --config isolyn.toml --workload echo --runtime gvisor < /dev/null
# {"error":{"code":"no_eligible_runtime",...},...}   exit status 3
```

From here, [serve it over HTTP](docs/guide/getting-started.md#4-call-it-over-http),
[use the library](docs/guide/getting-started.md#5-use-the-library) or
[run your own workload](docs/guide/getting-started.md#6-run-your-own-workload).
Native executables need a Linux AMD64 host prepared as described in the
[gVisor operator guide](docs/reference/gvisor.md#operator-boundary).

## Performance

Measured on the release revision `e58625d`, on a GitHub-hosted Ubuntu 24.04
AMD64 runner with 4 vCPUs, with both paths in the same job:

| Measurement | Isolyn | Direct runtime |
|---|---:|---:|
| Warm WebAssembly execution, 256-byte echo, p50 | 122.3 µs | 121.9 µs (Wasmtime) |
| Fresh gVisor sandbox per execution, static echo, median of 12 | 88.8 ms | 87.3 ms (runsc `20261207.3`) |

Warm execution reuses a prelinked module but always uses a fresh store. The
gVisor figure includes bundle preparation, sandbox start, the workload and
confirmed cleanup. Twelve pairs cannot measure that overhead precisely. Across
17 historical matched benchmark runs from M2 to M6, Isolyn's median execution
time ranged from 2.7% below to 5.8% above direct runsc. These runs covered
different development revisions and execution environments. Statistical
equivalence was not established. The local HTTP service added a median of 113 µs per request over the
library. A new process compiles each WebAssembly module again, at 49 to 113 ms
per module on hosted runners, because 0.1.1 has no persistent compilation
cache.

Against other systems, measured in three sessions each on hosted runners,
Isolyn's fresh gVisor sandbox was 5 to 9 times faster than OpenSandbox's
gVisor profile, while nsjail, which runs on the host kernel, was about 20
times faster than Isolyn. Isolyn's median latency for a fresh WebAssembly
instance was lower than Extism's in the sessions measured, but its p95 and p99
tails were higher. These are product-level comparisons between different
isolation boundaries and configurations, not general speed or security
claims. Runs, conditions and raw data are on the
[performance page](https://isolyn.dev/performance/) and in the
[benchmark documentation](docs/performance/benchmarks.md).

## Security model and limitations

Guest artifacts and their input are untrusted. The operator, the host kernel,
the selected runtime, the configuration and local HTTP callers are trusted.
Within that boundary, Isolyn denies capabilities by default, accepts only
pinned artifacts, fails closed when no runtime can meet a request, bounds
admission and output, and confirms cleanup before it releases capacity. Each
of these is mapped to named tests in the
[security verification matrix](docs/security/security-verification.md).

The limits matter as much:

- There has been no independent security review.
- The Wasmtime runtime shares the host process. A Wasmtime defect that escapes
  the sandbox reaches that process.
- The HTTP service binds to loopback and has no authentication or TLS. Do not
  expose it as a remote service.
- Admission and quarantine accounting are held in memory and do not survive
  the engine process. There is no durable accounting and no automatic
  recovery.
- gVisor needs a dedicated, operator-managed Linux AMD64 host.

Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).
The full list is in the [limitations](docs/guide/limitations.md), and the
boundary is described in the [threat model](docs/security/threat-model.md).

## Platform support

| Platform | Wasmtime | gVisor |
|---|---|---|
| Linux AMD64 | Verified | Verified on a prepared root worker |
| Linux ARM64 | Verified | Refused |
| macOS ARM64 | Verified for development, from crates.io or source | Refused |

Requirements and binary details are in
[platforms and compatibility](docs/guide/compatibility.md).

## Documentation

The documentation is published at [isolyn.dev/docs](https://isolyn.dev/docs/).

- **Start:** [getting started](docs/guide/getting-started.md),
  [integration examples](docs/guide/examples.md),
  [evaluation guide](docs/guide/evaluation-guide.md),
  [troubleshooting](docs/guide/troubleshooting.md)
- **Reference:** [execution contract](docs/reference/execution-contract.md),
  [CLI, HTTP API and configuration](docs/reference/api.md),
  [Rust API on docs.rs](https://docs.rs/isolyn),
  [gVisor operator guide](docs/reference/gvisor.md),
  [platforms and compatibility](docs/guide/compatibility.md)
- **Design and security:** [architecture](docs/architecture/architecture.md),
  [threat model](docs/security/threat-model.md),
  [security verification](docs/security/security-verification.md),
  [limitations](docs/guide/limitations.md)
- **Evidence:** [benchmarks](docs/performance/benchmarks.md),
  [competitive comparison](docs/performance/m5-competitive.md),
  [reproducing the benchmarks](docs/performance/reproduce.md)

Everything else, including the development records, is listed in the
[documentation index](docs/README.md).

## Project status

Isolyn 0.1.1 is a security maintenance release of the experimental
pre-release published as 0.1.0 on 2026-12-11. It updates Wasmtime from
48.0.11 to 48.0.12 for three upstream advisories and changes nothing else in
the engine. **Use 0.1.1 instead of 0.1.0:** `cargo audit` reports 0.1.0 as
vulnerable, and its exact Wasmtime pin cannot be updated by a lockfile
change. The [changelog](CHANGELOG.md#011-unreleased) gives each advisory and
its applicability. Releases are on [crates.io](https://crates.io/crates/isolyn)
and as [release archives](https://github.com/aamirabid-org/isolyn/releases).
Everything described above is implemented in 0.1.1. The `main` branch
has since added documentation, examples and the website, with no change to the
engine. Isolyn is pre-1.0, so a 0.y release may change the Rust API; changes
are recorded in the [changelog](CHANGELOG.md).

Planned work, such as a persistent compilation cache, is listed in the
[roadmap](docs/project/roadmap.md). None of it is available until it is
released.

## Contributing and community

- **Questions and ideas:** ask in
  [GitHub Discussions](https://github.com/aamirabid-org/isolyn/discussions).
  Feedback from real integrations is especially useful.
- **Bugs:** open an [issue](https://github.com/aamirabid-org/isolyn/issues)
  with the version, platform, configuration and the result JSON.
  [SUPPORT.md](SUPPORT.md) lists what to include.
- **Vulnerabilities:** report them privately as described in
  [SECURITY.md](SECURITY.md). Do not open a public issue.
- **Code and documentation:** [CONTRIBUTING.md](CONTRIBUTING.md) covers
  building, the test tiers and how evidence is recorded. Everyone taking part
  follows the [code of conduct](CODE_OF_CONDUCT.md).

## License

Isolyn is licensed under [Apache-2.0](LICENSE). The Isolyn name and logo are
covered by the separate [brand license](BRAND_LICENSE.md).
