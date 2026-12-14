# Example E1: tool execution for AI agents

An agent framework lets a model call tools. Some tools process untrusted input, such as web pages, uploaded documents and search patterns a model wrote. This example isolates the execution of registered tools on untrusted input. Each tool call runs a WebAssembly tool that the operator built and pinned by digest. The call has a deadline, a memory limit and an output limit, and gets no network, host files or host environment. A small Python runner turns every result into the next step for the agent loop.

It does not run code that a model generates. Every tool is a module the operator built and registered before the service started.

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. Read the [limitations](../../docs/guide/limitations.md) and the [threat model](../../docs/security/threat-model.md) first.

## What it contains

| File | Role |
|---|---|
| `tools/` | Three WASI tools in Rust, standard library only: `html_to_text`, `glob_grep` and `fetch_url` |
| `make-config.py` | Writes the operator configuration and pins each tool to the SHA-256 of its build |
| `tool_runner.py` | The agent framework's side: tool definitions, the HTTP call, and the mapping from result to action |
| `agent_demo.py` | Starts `isolyn serve`, replays the tool calls in `fixtures/tool_calls.json`, stops the service, and checks every result with `--check` |
| `fixtures/tool_calls.json` | Seven tool calls, as a model would emit them, with the expected result of each |

```text
  model (here: fixtures)          agent loop             isolyn serve (127.0.0.1:7341)
  ---------------------   tool    ----------   POST      ------------------------------
  {"tool": "glob_grep",   call -> tool_runner -> /v1/   -> policy check -> admission ->
   "arguments": {...}}            .py          executions   fresh Wasmtime instance of the
                          <-  action  <-  ExecutionResult  <-  pinned glob_grep.wasm
```

## Prerequisites

- Rust from rustup, with the WASI target: `rustup target add wasm32-wasip1`.
- Python 3.9 or later. Only the standard library is used.
- Linux or macOS. Nothing privileged: the service runs as your user on loopback.
- No model, API key or network service. The tool calls come from fixtures.

## Run it from the repository

From the root of a clone:

<!-- verify: dev -->
```sh
cargo build --release --locked --features cli
(cd examples/agent-tools/tools && cargo build --release --locked --target wasm32-wasip1)
python3 examples/agent-tools/make-config.py examples/agent-tools/tools/target/wasm32-wasip1/release
python3 examples/agent-tools/agent_demo.py --isolyn target/release/isolyn \
    --config examples/agent-tools/tools/target/wasm32-wasip1/release/isolyn.toml --check
```

## Run it with the published 0.1.0 release

The tools still build from this directory. Isolyn itself comes from crates.io:

<!-- verify: crate -->
```sh
cargo install isolyn --version 0.1.0 --locked --features cli
(cd examples/agent-tools/tools && cargo build --release --locked --target wasm32-wasip1)
python3 examples/agent-tools/make-config.py examples/agent-tools/tools/target/wasm32-wasip1/release
python3 examples/agent-tools/agent_demo.py --isolyn "$(command -v isolyn)" \
    --config examples/agent-tools/tools/target/wasm32-wasip1/release/isolyn.toml --check
```

Or from the release archive for Linux AMD64 or ARM64, checked against the published `SHA256SUMS`:

<!-- verify: archive -->
```sh
target="$(uname -m)-unknown-linux-gnu"
base=https://github.com/aamirabid-org/isolyn/releases/download/v0.1.0
curl -fsSLO "$base/isolyn-0.1.0-$target.tar.gz"
curl -fsSLO "$base/SHA256SUMS"
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf "isolyn-0.1.0-$target.tar.gz"
(cd examples/agent-tools/tools && cargo build --release --locked --target wasm32-wasip1)
python3 examples/agent-tools/make-config.py examples/agent-tools/tools/target/wasm32-wasip1/release
python3 examples/agent-tools/agent_demo.py --isolyn "isolyn-0.1.0-$target/isolyn" \
    --config examples/agent-tools/tools/target/wasm32-wasip1/release/isolyn.toml --check
```

With the GitHub CLI you can also check the archive's build provenance: `gh attestation verify "isolyn-0.1.0-$target.tar.gz" --repo aamirabid-org/isolyn`.

## Execution flow

1. `make-config.py` hashes each built tool and writes `isolyn.toml`. The operator policy requires `network = "denied"` and `host_filesystem = "denied"` for every execution. It allows 2 executions at once and 4 waiting, with ceilings of 3 s, 64 MiB and 64 KiB.
2. `agent_demo.py` starts `isolyn serve`. At startup the service reads every tool, checks its digest and compiles it before it accepts a request. A changed file stops the service from starting.
3. For each call, `tool_runner.run_tool_call` looks up the tool definition and builds the tool's stdin from the arguments. It adds the tool's limits and requirements, then posts the call to `/v1/executions`. Every call states `network: denied` and `host_filesystem: denied` itself. If the operator ever relaxed the policy, Isolyn would refuse the call rather than run it with less isolation.
4. The runner maps the response to an action: `respond`, `tool_error`, `give_up`, `retry`, `refuse` or `alert`. The docstring of `ToolResult` defines them. It retries `queue_full` and `admission_timed_out` three times with backoff.
5. After the last call, the demo checks that `/v1/health` reports no execution in flight and no quarantined capacity. It then sends `SIGTERM` and requires exit status 0, which the service gives only after every execution's cleanup is confirmed.

## Expected results

The CI run behind each row is listed in the [L3 acceptance record](../../docs/records/m7/M7_L3_ACCEPTANCE.md). Timings vary between machines. Everything in this table was produced by Isolyn during the run. None of it is mocked.

| Call | What the tool does | Isolyn result | Runner action |
|---|---|---|---|
| `summarise-page` | Strips a page with a `<script>` element and an HTML comment | `succeeded` | `respond` with the text only |
| `oversized-page` | Converts a 540 KB page | `succeeded`, `stdout_truncated: true`, exactly 4,096 bytes kept | `respond`, with a truncation note for the model |
| `search-log` | Matches `*ERROR*timeout*` against a log | `succeeded` | `respond` |
| `pathological-pattern` | Matches a 13-star pattern against 200 characters. The naive backtracking would take hours. | `timed_out` at the tool's 500 ms deadline | `give_up`: do not repeat the call |
| `fetch-internal-address` | Tries to fetch `http://169.254.169.254/` (a cloud metadata address) | `guest_failed`. The tool reports `environment variables visible: 0` and `HTTP_PROXY: not set`, although the service process has both `HTTP_PROXY` and `AGENT_API_KEY` set. `/etc/hosts` is not found, and the connection fails with `operation not supported on this platform`. | `tool_error` |
| `needs-network` | `web_search` is declared as needing `network: allowed` | HTTP 400 `conflicting_requirements` before anything runs | `refuse`, and the operator is told |
| `invented-tool` | The model names a tool that does not exist | Not sent to Isolyn | `tool_error` listing the real tools |

The demo then prints `after the calls: ok, in_flight 0, queued 0, quarantined 0`, and `isolyn serve exited with status 0 after SIGTERM`.

**Simulated, and labelled as such in the output.** The last line, `SIMULATED, not produced by this run: cleanup_failed -> alert`, passes a hand-written response through the runner. An example cannot safely make Isolyn fail to confirm cleanup, so this only shows the runner's handling of that response. Real cleanup failures were produced by fault injection on a disposable runner: the native gVisor [cleanup fault runs](../../docs/reference/gvisor.md#m5-cleanup-fault-verification) and run [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465).

### Why `fetch_url` cannot connect

WASI Preview 1 has no call that opens an outbound connection. A module can only use sockets the host hands it, and Isolyn hands it none. It also gives no preopened directories and no environment variables. The tool's attempt therefore fails inside the module: Rust's standard library reports `operation not supported on this platform`. This is the [Wasmtime profile](../../docs/reference/execution-contract.md) at work (`network: denied`, `host_filesystem: denied`). Isolyn does not intercept a network request here. In the gVisor profile, by contrast, a guest has a private loopback interface and no other network.

## Where a model plugs in

`FixtureModel` in `agent_demo.py` stands where the model goes. A real integration keeps `tool_runner.py` as it is and implements two methods with its provider's tool-calling API:

- `next_tool_call()` sends the conversation and tool schemas to the model. It returns the next tool call as `{"tool": name, "arguments": {...}}`, or `None` once the model has answered.
- `observe(call, result)` appends the tool result to the conversation. For `respond` and `tool_error` that is `result.content`. For `give_up` and `refuse` it is a short failure notice. An `alert` goes to your monitoring and never to the model.

Treat every tool output as untrusted text. Isolyn contains what a tool can touch. It does nothing about what the output says, such as instructions embedded in a fetched page.

## Why Isolyn here

Compared with running these tools directly, in a subprocess or in Wasmtime embedded by hand:

**What Isolyn adds**

- **Pinned artifacts.** The service loads only files whose SHA-256 matches the configuration. A replaced tool binary stops startup.
- **Policy refusal with stable codes.** A tool that needs more than the operator allows is refused before it runs, with `conflicting_requirements` or `no_eligible_runtime`. The framework can map those codes without parsing messages.
- **Per-call limits with ceilings.** Each tool sets its own deadline, memory and output limits, and no call can exceed the operator's ceilings. Truncation is reported, not silent.
- **One result shape** for success, tool failure, timeout, memory exhaustion, cancellation and infrastructure errors. The same shape comes from the [Rust library and the CLI](../../docs/reference/api.md), so the mapping in `tool_runner.py` covers every outcome.
- **Bounded admission.** At most `max_in_flight` calls run and `max_queued` wait. Anything more is refused at once with `queue_full`, never queued without limit.
- **Confirmed cleanup.** Capacity returns only after cleanup is confirmed. Otherwise it stays quarantined and `/v1/health` reports `degraded`.

Hand-embedding Wasmtime gives you the sandbox. It leaves the digest checks, epoch deadlines, memory limiter, output cap, admission control, result mapping and HTTP hardening for you to write and test.

**What it costs** (measured, with runs)

- **The HTTP service.** An echo through the service on a persistent connection took 259.0 µs at p50, against 145.5 µs through the library. The median paired difference was 113 µs. `benches/service.rs` on the release revision `e58625d`, hosted Ubuntu 24.04 AMD64 runner (4 vCPU AMD EPYC 9V74, client and server on the same runner): a 256-byte WASI echo, 300 uncontended paired trials after 30 warm-up runs, path order rotated each trial. The figure is the median of the per-trial differences (HTTP minus library), not the difference of the two medians. [Run 48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880), [evidence](../../docs/benchmarks/m6-public-baseline-48843753880.log). A new connection per request, as `urllib` makes, added a median 107.9 µs over the library on a 2 vCPU runner, against 52.8 µs with a reused connection. [Run 48683721810](https://github.com/aamirabid-org/isolyn/actions/runs/48683721810)
- **Compilation.** Every service start compiles each tool for each worker, at 49–113 ms per module in a new process on hosted runners. There is no persistent cache. [M5 §1.4](../../docs/performance/m5-competitive.md#14-setup-and-compilation)
- **No warm instances.** Every call gets a fresh instance. That is the isolation property, but a tool that builds a large index cannot keep it between calls.

**Limitations and trade-offs**

- Wasmtime runs **inside the service process**. A Wasmtime defect that escapes the sandbox reaches that process, so run the service as an unprivileged user with nothing secret in its environment. This example sets a fake `AGENT_API_KEY` only to show the tool cannot read it.
- The memory limit covers the tool's **linear memory**, not host-side buffers. The deadline is **cooperative**: it interrupts at Wasm interruption points and host-call boundaries.
- The service binds **loopback only and has no authentication**. Any local process can call it. See [local exposure](../../docs/reference/api.md#local-exposure).
- Tools must be **WASI Preview 1 commands**: stdin in, stdout out, no arguments, no blocking clock waits.

## What this example does not show

- Running code that a model writes. Isolyn 0.1.0 runs only artifacts registered at startup.
- Tools that need network access. 0.1.0 has no network allowlists or egress policy, so `web_search` cannot be granted.
- A real model or provider SDK, streaming, or a multi-step plan.
- Native tools in a gVisor sandbox. Example [E3](../job-worker/README.md) shows the mixed configuration.
- Authentication, multi-tenant separation, or exposure beyond loopback.
