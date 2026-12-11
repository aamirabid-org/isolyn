# Isolyn

Isolyn runs short-lived, operator-registered workloads under explicit limits
and denied-by-default capabilities. It supports two runtimes:
- **Wasmtime:** WASI Preview 1 modules, in process.
- **gVisor:** static Linux executables, in a fresh sandbox for every execution.

You can use it as a Rust library, a CLI or a loopback HTTP service. All three
return the same results and errors.

> **Status: experimental.** Isolyn has not been independently security reviewed.
> It is not intended for hostile multi-tenant production use. See
> [SECURITY.md](SECURITY.md), the [threat model](docs/THREAT_MODEL.md) and the
> [limitations](docs/LIMITATIONS.md).

## Who it is for

Teams that run small custom functions inside their own product: user-defined
transforms, validation rules, routing logic or pricing hooks in a SaaS or
workflow service. These functions should run with known limits and no
access to the host.

Isolyn is a fit when:

- an operator decides which artifacts may run, and pins each one by SHA-256;
- each execution must start clean, with no state carried between calls;
- requests must not be able to raise limits or relax policy, and a request
  Isolyn cannot isolate as asked is refused rather than run with weaker
  guarantees;
- some functions are WebAssembly and others need a native Linux executable,
  and both should share one lifecycle, policy and result format.

It is not a sandbox-as-a-service platform. It has no interactive sessions,
container images, file APIs, arbitrary uploads or remote execution.

## Quick start

You need Rust 1.95 or later. Nothing else is required for the Wasmtime runtime.
The first build compiles Wasmtime. On 2-vCPU GitHub-hosted runners it took
about 6.5 minutes on AMD64 and 4.5 minutes on ARM64
([measurement](docs/benchmarks/m6-install-verification-48805948776.log)).
Later builds are incremental.

```sh
git clone https://github.com/aamirabid-org/isolyn
cd isolyn
cargo build --release --locked --features cli
printf 'hello, isolyn' | target/release/isolyn run \
  --config docs/api/examples/isolyn.toml --workload echo
```

The result is one JSON document (abridged here):

```text
{"outcome":"succeeded","exit_code":0,"stdout_base64":"aGVsbG8sIGlzb2x5bg==",
 "decision":{"selected":"wasmtime",...},"elapsed_us":1579,...}
```

The [example configuration](docs/api/examples/isolyn.toml) registers one
module by digest and sets these ceilings:
- a 3-second deadline;
- 64 MiB of memory;
- 64 KiB of output.

It also denies network and host filesystem access. A request that asks for
more is refused before anything runs:

```sh
target/release/isolyn run --config docs/api/examples/isolyn.toml \
  --workload echo --runtime gvisor < /dev/null
# {"error":{"code":"no_eligible_runtime",...},...}   exit status 3
```

Prebuilt binaries for Linux AMD64 and ARM64 are attached to each
[GitHub release](https://github.com/aamirabid-org/isolyn/releases), with
checksums. They need glibc 2.34 or later; see
[COMPATIBILITY.md](docs/COMPATIBILITY.md#prebuilt-binaries). You can also
install the CLI from crates.io, which compiles it locally:
`cargo install isolyn --locked --features cli`.

**Next steps:**
- **Serve over HTTP:** run `isolyn serve --config docs/api/examples/isolyn.toml`,
  then call it with [curl](docs/api/examples/curl.sh),
  [Python](docs/api/examples/client.py) or [Node.js](docs/api/examples/client.mjs).
  The JSON contract is in [docs/API.md](docs/API.md).
- **Embed the library:** see [examples/embed.rs](examples/embed.rs).
- **Build your own workloads:** follow the
  [evaluation guide](docs/EVALUATION_GUIDE.md), which builds three realistic
  workloads and calls them from the CLI, HTTP, Python, Node.js and Rust.
- **Run native executables under gVisor:** this needs a prepared Linux AMD64 host. See
  [GVISOR.md](docs/GVISOR.md#operator-boundary).

## What it guarantees

Each guarantee below is enforced per execution and verified by named tests,
listed in the [security verification matrix](docs/SECURITY_VERIFICATION.md):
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

The Wasmtime runtime shares the host process: interruption is cooperative, and
there is no hard limit on host memory. Use gVisor where a separate kernel
boundary is needed.

## How it compares

Isolyn's competitive evaluation compared it with Extism, nsjail and
OpenSandbox on hosted runners. In summary
([full comparison](docs/M5_COMPETITIVE.md#49-positioning)):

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
[BENCHMARKS.md](docs/BENCHMARKS.md).

## Platforms

| | Wasmtime | gVisor |
|---|---|---|
| Linux AMD64 | Verified | Verified (prepared root worker, runsc `20261207.3`) |
| Linux ARM64 | Verified | Refused |
| macOS ARM64 | Verified for development | Refused |

Details, requirements and prebuilt binaries are covered in
[docs/COMPATIBILITY.md](docs/COMPATIBILITY.md).

## Documentation

| Topic | Document |
|---|---|
| What a request can ask for, and what each runtime enforces | [Execution contract](docs/EXECUTION_CONTRACT.md) |
| CLI and HTTP API | [API](docs/API.md) |
| Design | [Architecture](docs/ARCHITECTURE.md) |
| Security model and verification | [Threat model](docs/THREAT_MODEL.md), [security verification](docs/SECURITY_VERIFICATION.md) |
| Performance | [Benchmarks](docs/BENCHMARKS.md) |
| What it does not do | [Limitations](docs/LIMITATIONS.md) |
| Everything else | [Documentation index](docs/README.md) |

## Project

- **Changes:** see [CHANGELOG.md](CHANGELOG.md). Isolyn is pre-1.0, so a 0.y
  release may change the Rust API.
- **Contributing:** see [CONTRIBUTING.md](CONTRIBUTING.md). The project
  follows a [Code of Conduct](CODE_OF_CONDUCT.md).
- **Getting help:** see [SUPPORT.md](SUPPORT.md).
- **Reporting vulnerabilities:** report them privately, as described in
  [SECURITY.md](SECURITY.md).

Licensed under the [Apache License 2.0](LICENSE).
