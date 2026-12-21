# Integration examples

<!-- description: Three Isolyn integrations verified in CI: registered tools for AI agents over HTTP, operator-approved plugins in a Rust application, and mixed WebAssembly and gVisor jobs. -->

Three complete examples show Isolyn 0.1.1 in realistic integrations. Each one is a directory under [`examples/`](../../examples/README.md) with its own README covering:

- architecture and prerequisites;
- commands and expected results;
- a "Why Isolyn here" section, comparing it with integrating the runtime directly;
- a list of what the example does not show.

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. Read the [limitations](limitations.md) first.

| Aspect | [E1: agent tools](../../examples/agent-tools/README.md) | [E2: plugin host](../../examples/plugin-host/README.md) | [E3: job worker](../../examples/job-worker/README.md) |
|---|---|---|---|
| Scenario | An agent framework runs registered tools on untrusted input: web pages, documents, model-written patterns | A Rust application calls operator-approved plugins on untrusted documents | A queue worker runs conversion, validation and report jobs, some of which need a separate kernel boundary |
| Interface | Loopback HTTP, Python standard library client | Rust library (`isolyn = "=0.1.1"`) | Loopback HTTP, Python standard library worker |
| Runtimes | Wasmtime | Wasmtime | Wasmtime, plus gVisor in `mixed` mode |
| Real behavior shown | Deadline expiry on a runaway pattern; truncated output; no network, files or environment for the tool; policy refusal of a tool that wants the network; clean shutdown | Tampered plugin refused; memory, deadline and output limits; fresh instance per call; cancellation; `QueueFull` at the concurrency bound; refusal of an unavailable guarantee | Runtime selection by requirement; refusal when gVisor is required but unavailable; `queue_full` backpressure with requeueing; dead-lettering by outcome; fail-closed start |
| Simulated (labeled) | `cleanup_failed` handling | none | `cleanup_failed` handling |
| Needs | Rust, Python 3.9+ | Rust 1.95+, crates.io access | Rust, Python 3.9+; for `mixed`, a [prepared gVisor host](../reference/gvisor.md#operator-boundary) |
| Verified on | CI: Ubuntu 24.04 AMD64 (source and crate) and ARM64 (release archive). By hand: macOS ARM64. | CI: Ubuntu 24.04 AMD64, from crates.io and from source. By hand: macOS ARM64. | `portable`: as E1. `mixed`: Linux AMD64 only, on a prepared gVisor host. Verified natively with the built and the published binary (see below). |

None of the examples needs a model, an API key, a paid service or a dependency beyond the Rust and Python standard libraries and the published crate.

## Choosing one

- **You run code on behalf of a model or user, from a fixed set of tools.** Start with E1. Its `tool_runner.py` maps every Isolyn outcome to an action for the agent loop, and its README shows where a provider's tool-calling API plugs in. It isolates the execution of registered tools. It does not run code a model writes.
- **You are extending a Rust application.** Start with E2. It is a standalone Cargo project that uses only the public library API.
- **You run background jobs, or need native Linux binaries.** Start with E3. Its `portable` mode uses Wasmtime only, as your user; it is verified on Linux AMD64 and ARM64 and on macOS ARM64. Its `mixed` mode adds gVisor on a prepared Linux AMD64 host and documents the full operator setup.

## Running them

Each README has a "Run it" block for a clone of the repository and, for E1 and E3, blocks for the published crate and release archive. Run them from the repository root. Example:

```sh
cargo build --release --locked --features cli
(cd examples/agent-tools/tools && cargo build --release --locked --target wasm32-wasip1)
python3 examples/agent-tools/make-config.py examples/agent-tools/tools/target/wasm32-wasip1/release
python3 examples/agent-tools/agent_demo.py --isolyn target/release/isolyn \
    --config examples/agent-tools/tools/target/wasm32-wasip1/release/isolyn.toml --check
```

With `--check`, each example compares every result with its expected outcome and exits 1 on any difference. E2 always checks.

## How they are verified

CI runs the commands from each README's marked blocks exactly as written. E3's `mixed` commands need a prepared gVisor host and are not among them; the native workflow below runs that mode instead. [`scripts/readme-commands.py`](../../scripts/readme-commands.py) extracts every block marked `<!-- verify: NAME -->` and fails if a README loses one.

| Check | Where | What it runs |
|---|---|---|
| Development CI, on every change to the examples or the engine | `ci.yml`, job "Matched echo (linux/amd64)" | The `dev` blocks of all three READMEs against the release build of the change. E2 runs a second time against the checkout's `src/`. E3's `mixed` configuration must refuse to start without the gVisor setup. |
| Published release | `published.yml`, dispatched | The `crate` blocks with `cargo install isolyn --version 0.1.1`. E2 runs against `isolyn = "=0.1.1"` from crates.io, whose lockfile checksum must equal the published crate's. The `archive` blocks run on AMD64 and ARM64 with the downloaded archive, after its `SHA256SUMS` and attestation checks. |
| gVisor | `gvisor-native.yml` with `example: e3`, from `main` only | E3 in `mixed` mode on a fresh hosted VM, inside a delegated systemd service. It runs once with the binary built from `main` and once with the published v0.1.0 binary. Sandbox state must be unchanged afterwards. Passed in [run 49359663789](https://github.com/aamirabid-org/isolyn/actions/runs/49359663789). |

The runs and their results for L3 are in the [L3 acceptance record](../records/m7/M7_L3_ACCEPTANCE.md).

## Real and simulated results

Every result an example prints was produced by Isolyn during that run, unless the line starts with `SIMULATED`. Examples cannot safely make Isolyn fail to confirm cleanup, so E1 and E3 pass one hand-written `cleanup_failed` response through their own handling code and label it. The real behavior comes from fault injection on disposable runners, recorded in [M5 cleanup fault verification](../reference/gvisor.md#m5-cleanup-fault-verification) and run [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465).

## What the examples share

- **Only operator-registered artifacts.** Every workload is built before the service starts and pinned by SHA-256 in the configuration. No example runs code uploaded or generated at request time; Isolyn 0.1.1 cannot.
- **Requirements stated by the caller.** E1 states `network: denied` and `host_filesystem: denied` on every call. E3 states each job's guarantee. A requirement the host cannot meet is refused, never weakened.
- **Clean shutdown checked.** The HTTP examples finish by checking `/v1/health` for zero in-flight and quarantined capacity. They then require `isolyn serve` to exit 0 after `SIGTERM`.

The measured costs each README quotes (the HTTP service, compilation per process, a fresh gVisor sandbox per job) link to their runs. The [benchmarks](../performance/benchmarks.md) and the [competitive comparison](../performance/m5-competitive.md) have the full context.
