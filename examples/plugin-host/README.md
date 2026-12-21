# Example E2: operator-approved plugins in a Rust application

An application accepts plugins from its operators. They can be written in any language that compiles to WASI Preview 1. The application must call them on untrusted documents without letting a plugin read the host, outlive its time budget, use unbounded memory or output, or delay the rest of the application. This example is that host, built on the Isolyn library and nothing else.

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. Read the [limitations](../../docs/guide/limitations.md) and the [threat model](../../docs/security/threat-model.md) first.

## What it contains

| File | Role |
|---|---|
| `Cargo.toml`, `Cargo.lock` | A standalone application that depends on `isolyn = "=0.1.0"` from crates.io and nothing else. Its own lockfile pins every transitive dependency, at the same versions as the repository's `Cargo.lock`, which CI checks with `cargo-deny` and `cargo-audit`. |
| `src/main.rs` | The host. It loads the approved plugins, then runs nine demonstrations, checking each one. It exits 1 if any check fails. |
| `plugins/` | Three WASI plugins in Rust, standard library only: `word_count`, `redact`, and `misbehave`, which is deliberately badly behaved |
| `approve.sh` | The operator's approval step. It writes `plugins.sha256`, in `sha256sum` format, next to the built plugins. |

```text
  operator                        application process
  --------                        ------------------------------------------------
  build plugins  ->  plugins.sha256  ->  WasmtimeExecutor::register(name, bytes, digest)
                                         (one executor per worker, 2 workers)
                                                   |
  untrusted document  ->  Engine::execute(Request { workload, input, limits,
                                                    requirements, cancellation })
                                                   |
                           Report { decision, outcome, stdout, stderr, elapsed }
```

The application chose `max_in_flight = 2` and `max_queued = 0`: it would rather refuse a plugin call than wait for one.

## Prerequisites

- Rust 1.95 or later from rustup, with the WASI target: `rustup target add wasm32-wasip1`.
- Network access to crates.io, to fetch `isolyn 0.1.1` and its dependencies.
- Linux or macOS. Nothing privileged.

## Run it

From the root of a clone. This uses the published crate, as any application would:

<!-- verify: dev -->
```sh
(cd examples/plugin-host/plugins && cargo build --release --locked --target wasm32-wasip1)
sh examples/plugin-host/approve.sh examples/plugin-host/plugins/target/wasm32-wasip1/release
cargo run --release --locked --manifest-path examples/plugin-host/Cargo.toml -- \
    examples/plugin-host/plugins/target/wasm32-wasip1/release
```

The same commands are the published-release check. CI also builds the host against the repository's own `src/` instead of the crates.io package, with a Cargo `patch` on a scratch copy of the lockfile, to catch any difference between the two.

## Execution flow and expected results

All output below comes from the run itself. Nothing is simulated. Timings vary between machines.

| Step | What the host does | Result |
|---|---|---|
| 1 | Reads `plugins.sha256`. For each listed file, registers its bytes in both workers under the digest from the manifest, never a digest of the file itself. | Each plugin is compiled once per worker (tens of ms each) |
| 2 | Changes one byte of a copy of `redact.wasm` and registers it under the approved digest, as if the file had been replaced on disk | Refused: `artifact SHA-256 digest mismatch`. The digest is checked before the module is parsed. |
| 3 | Runs `word_count` and `redact` on the same document from two threads | Both `Succeeded`. `redact` turns the e-mail address and the card number into `[redacted]`. |
| 4 | Calls `misbehave state` twice. It counts calls in a `static`, counts environment variables, and reads `/etc/passwd` and `.` | Both calls print `calls seen by this instance: 1` and `environment variables: 0`. Both file reads fail with `No such file or directory`. The host process has dozens of environment variables of its own. |
| 5 | `misbehave alloc` with 16 MiB of memory, `spin` with a 300 ms deadline, and `flood` with 4 KiB of output | `ResourceExhausted`; `TimedOut` after about 300 ms; `Succeeded` with exactly 4,096 bytes kept and `truncated` set |
| 6 | Starts `misbehave spin` with a 3 s deadline and cancels it from another thread after 100 ms | `Cancelled` after about 100 ms |
| 7 | Keeps both workers busy with `spin`, then makes a third call | The third call is refused at once with `QueueFull`. The two busy calls end `TimedOut`. |
| 8 | Requests `word_count` with the requirement `Isolation(GvisorSandbox)` | Refused before it runs: `NoEligibleRuntime`. Wasmtime is `Unsupported`, and gVisor is `DisabledByPolicy`. |
| 9 | Reads capacity | `in_flight: 0, queued: 0, quarantined: 0` |

The output ends with `all checks passed`. The CI runs are listed in the [L3 acceptance record](../../docs/records/m7/M7_L3_ACCEPTANCE.md).

### What "isolation between plugins and from the host" means here

Every call gets a new Wasm instance with its own linear memory. A plugin's globals, heap and statics are gone when the call returns, which step 4 shows by the counter starting at 1 each time. A plugin cannot address another plugin's memory or the host's memory, and gets no files, environment, sockets or clock waits. All of this comes from Wasmtime and the WASI profile Isolyn configures ([execution contract](../../docs/reference/execution-contract.md)). Isolyn adds the pinned registration, the limits, the refusal paths and the capacity accounting around it.

## Why Isolyn here

Compared with embedding Wasmtime and `wasmtime-wasi` directly:

**What Isolyn adds**

- **Digest-pinned registration.** `register(name, bytes, digest)` refuses bytes that do not match before compiling them. Step 2 is one call, not code you write.
- **Per-call limits in one struct** (`Limits { timeout, memory_bytes, output_bytes }`), checked against the operator's ceilings. Exhaustion, deadline and truncation are reported as distinct outcomes.
- **Cancellation** through a token that any thread can trigger.
- **Bounded admission** across workers, with `QueueFull` instead of unbounded waiting, and `capacity()` for monitoring.
- **Requirements checked before execution.** A call that needs a guarantee no configured runtime provides is refused with a decision you can log. It is never run with weaker isolation.
- **The same contract as the CLI and HTTP service.** If plugins later move out of process, the outcomes and limits stay the same.

Doing this by hand means writing and testing the epoch deadline thread, the memory limiter, output capture with a shared budget, cancellation, the import allowlist and the admission pool.

**What it costs** (measured, with runs)

- **Per call.** On the public-runner baseline (4 vCPU AMD EPYC 9V74), a warm echo took 122.3 µs at p50 through Isolyn and 121.9 µs through direct Wasmtime. [Run 48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880), [evidence](../../docs/benchmarks/m6-public-baseline-48843753880.log)
- **Per process.** Every plugin is compiled again for every worker when the application starts, at 49–113 ms per module in a new process on hosted runners. Isolyn 0.1.1 has no persistent compilation cache. [M5 §1.4](../../docs/performance/m5-competitive.md#14-setup-and-compilation)
- **Tails.** Echo p95 was around 1 ms, against 0.21–0.36 ms for Extism's fresh plugin. [M5 §1.3](../../docs/performance/m5-competitive.md#13-tails-an-isolyn-weakness)
- **Binary size and build time.** Isolyn brings Wasmtime and Cranelift with it. The first release build takes a few minutes.

**Limitations and trade-offs**

- Plugins run **inside the application process**. A Wasmtime defect that escapes the sandbox reaches the application. A boundary against that needs a separate process or the gVisor runtime (example [E3](../job-worker/README.md)).
- The memory limit covers **linear memory only**. The deadline is **cooperative**: it interrupts at Wasm interruption points and host-call boundaries.
- Plugins are **WASI Preview 1 commands**: whole input on stdin, whole output on stdout. There is no plugin API with typed functions, no host functions and no component model.
- There are **no warm instances or plugin state** between calls, by design.

## What this example does not show

- Loading plugins at run time. Registration happens before the engine is shared, so a new plugin means a new engine.
- Signing or a trust chain for plugins. The manifest here is a local file. In production, its digests come from your release records.
- Host functions that plugins can call back into.
- Async integration. `Engine::execute` blocks, so call it from a thread pool or `spawn_blocking`.
- gVisor. The policy here allows Wasmtime only.
