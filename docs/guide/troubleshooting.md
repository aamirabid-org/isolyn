# Troubleshooting

Each entry starts from a message Isolyn 0.1.0 prints, then explains why and what to do. Every message on this page was captured from a release build of the 0.1.0 source on macOS ARM64 on 2026-12-14, or comes from the source or the recorded CI runs cited with it. Paths and identifiers in the messages will differ on your machine. The same messages come from the CLI, the HTTP service and, as `Display` text, the library.

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use.

## Startup: `configuration rejected`

`isolyn check`, `run` and `serve` validate the whole configuration, read every artifact and prepare every worker before doing anything else. Any problem prints `isolyn: configuration rejected: …` and exits with status 2. Nothing runs, and the service never accepts a connection.

| Message | Cause | What to do |
|---|---|---|
| `artifact echo-wasm: sha256 digest mismatch` | The file at `path` is not the file the configuration pins | Rebuild deliberately and update `sha256` from your build record. If you did not change the file, treat it as tampering. |
| `unknown-key.toml: TOML parse error at line 3, column 1` … `unknown field `retries`, expected one of `priority`, `allow_sandbox_loopback`, `requirements`` | A misspelled or unsupported key. Unknown keys are rejected, not ignored. | Use the keys in the [configuration reference](../reference/api.md#configuration) |
| `service.listen 0.0.0.0:7340 is not a loopback address; remote exposure is not supported` | The service listens on loopback only. It has no authentication. | Keep a loopback address. Put anything remote behind your own authenticated proxy, at your own risk. |
| `limits.timeout_ms 10000 exceeds the largest runtime maximum 3000` | A ceiling above every configured runtime's maximum. Wasmtime allows at most 3000 ms and 64 MiB. | Lower it. `isolyn check` on a valid configuration prints each runtime's maximums. |
| `artifact echo-wasm needs a [gvisor] section` | An artifact names a runtime with no workers configured | Add the runtime's section, or change the artifact's `runtime` |
| `artifact echo-wasm: invalid WASI artifact: unsupported host import` | The module imports something outside WASI Preview 1 as Isolyn provides it. Rust's `std::thread::sleep` imports `poll_oneoff`, for example. | Remove blocking clock waits and non-WASI imports. Workloads read stdin and write stdout. |
| `artifact echo-wasm: invalid WASI artifact: expected _start: () -> ()` | Not a WASI command module. For example, it was built for `wasm32-unknown-unknown`, or as a library. | Build a binary for `wasm32-wasip1` |
| `missing.toml: No such file or directory (os error 2)` | Wrong path. Artifact `path`s are relative to the configuration file, not to your shell. | Check both |
| `gvisor worker: gVisor requires a Linux AMD64 worker` | A `[gvisor]` section on macOS, ARM64 or another unsupported host | Remove the section on this host. gVisor runs only on a prepared Linux AMD64 worker. |
| `gvisor worker: native execution requires an operator-managed root worker` | A `[gvisor]` section in a process that is not root | Run the gVisor worker as described in the [operator setup](../reference/gvisor.md#operator-boundary). Do not run it on a developer machine. |
| `gvisor worker: operator directories must be root-owned and protected from writes`, `… must be absolute and free of symlinks`, `native scratch directory must be private to the worker`, `the configured cgroup must be on cgroup v2`, `cpu, memory and pids must be delegated to native job cgroups`, `gVisor runtime or artifact digest mismatch` | One of the gVisor operator boundary checks failed. The last one means the runsc files are not the pinned `20261207.3` release, or a native artifact does not match its digest. | Fix the named condition. Each is explained in the [operator setup](../reference/gvisor.md#operator-boundary). |

When `serve` cannot bind, the message is not a configuration error but `isolyn: listen on 127.0.0.1:7340: Address already in use (os error 48)` (error 98 on Linux), with exit status 2. Another process, often an earlier `isolyn serve`, holds the port. Stop it or choose another `listen` port.

## Requests refused before they run

These come back as HTTP errors from the service, or as an `error` object with exit status 3 from `isolyn run`. Nothing ran, and no guest output exists.

| Code (HTTP) | Example message | What to do |
|---|---|---|
| `invalid_request` (400) | ``unknown field `input`, expected one of `workload`, `runtime`, `input_base64`, `limits`, `requirements` `` | Fix the request against the [JSON schema](../api/isolyn-v1.schema.json). Input is `input_base64`. |
| `conflicting_requirements` (400) | `network requirement "allowed" conflicts with "denied"` | The request asks for a guarantee the operator's policy contradicts. Do not retry. Change the request, or ask the operator. |
| `too_many_requirements` (400) | | Name each guarantee at most once |
| `unknown_workload` (404) | `workload is not registered` | Check the name against `GET /v1/workloads` or `isolyn check` |
| `no_eligible_runtime` (422) | `no runtime satisfies the request: wasmtime: timeout_ms 5000 exceeds 3000` | Read `decision.candidates`. Each runtime's status says why it was not eligible: `invalid_limits`, `unsupported` (with the `requirement`), `unavailable` (not configured or no healthy worker), `disabled_by_policy`, `no_variant`, `input_too_large`. Lower the limits, or change the requirement or the runtime. Isolyn never runs the request elsewhere instead. |
| `queue_full` (503) | `execution queue is full` | Every execution slot and queue position is taken. Retry with backoff ([E3](../../examples/job-worker/README.md) shows one way), or raise `[admission]` if the host has capacity. |
| `admission_timed_out` (503) | | The deadline passed while the request waited. Queue time counts against `timeout_ms`. Retry later, or allow more time. |
| `cancelled` (503) | | The client disconnected, or the caller cancelled, while it was queued |
| `runtime_unavailable` (503) | | The selected runtime lost its last healthy worker while the request waited. Check `/v1/health`. Operator attention is needed. |
| `capacity_quarantined` (503) | | All capacity is held by executions whose cleanup was not confirmed. Operator attention is needed; restart only after inspecting the host (see [below](#cleanup_failed-and-degraded-health)). |
| `unsupported_media_type` (415) | `Content-Type must be application/json` | Send `Content-Type: application/json`, with no `Content-Encoding` |
| `payload_too_large` (413) | | The input exceeds 1 MiB, or the body exceeds 1,414,488 bytes after base64. Send less, or split the work. |
| `request_timeout` (408) | | The body did not arrive within `body_timeout_ms` |
| `invalid_host` (421) | `Host must name the loopback listener` | Call `127.0.0.1:PORT` or `localhost:PORT`. Other host names are refused to block DNS rebinding. |
| `origin_forbidden` (403) | `browser-origin requests are not accepted` | The request carried an `Origin` or a cross-site `Sec-Fetch-Site` header. Browsers cannot call the service. Call it from your backend. |
| `too_many_connections` (503) | | Above `max_connections`. Reuse connections, or raise the limit. |
| `shutting_down` (503) | | The service is stopping. Retry against the next instance. |
| `not_found` (404), `method_not_allowed` (405) | | Use the [documented endpoints](../reference/api.md#endpoints) |
| `internal_error` (500) | | An unexpected server failure. Report it with the service log ([SUPPORT.md](../../SUPPORT.md)). |

`isolyn run --runtime gvisor` with the example configuration shows `no_eligible_runtime` with `excluded_by_preference` for Wasmtime and `disabled_by_policy` for gVisor. That is the expected refusal: the example policy allows Wasmtime only.

## Executions that ran but did not succeed

A response with HTTP 200 (exit status 1 from `isolyn run`) means the workload started. Its `outcome` says how it ended.

| Outcome | What it means | What to do |
|---|---|---|
| `guest_failed` | The workload exited non-zero or trapped. `exit_code` and `stderr_base64` carry its own diagnostics. | Usually bad input. Show the error to whoever supplied it; retrying the same input will not help. |
| `timed_out` | The deadline passed. Time spent queued counts. | Raise `limits.timeout_ms` up to the ceiling, or treat the input as too expensive ([E1](../../examples/agent-tools/README.md) shows a runaway pattern). |
| `resource_exhausted` with `exhausted_limit: memory_bytes` | The workload reached its memory limit: Wasmtime linear memory, or the gVisor workload cgroup | Raise `memory_bytes` up to the ceiling, or reduce the input |
| `stdout_truncated` / `stderr_truncated` set | Output exceeded `output_bytes`, which stdout and stderr share. The rest was discarded. | Raise `output_bytes` (at most 64 KiB), or make the workload write less |
| `cancelled` | The caller cancelled, or the HTTP client disconnected | Expected if you cancelled. Otherwise check client timeouts. |
| `infrastructure_error` | The result says nothing about the workload. `error.code` is `runtime_error`, `backend_error`, `worker_quarantined` or `cleanup_failed`. | See the next section |

### `cleanup_failed` and degraded health

`error.code: cleanup_failed` carries the `original_outcome` the workload reached. It means Isolyn could not confirm that the execution's sandbox, cgroup, runtime state and scratch files were gone. The capacity stays charged ("quarantined"), and `/v1/health` reports `status: degraded`. For gVisor the worker is retired. The native suite produces this deliberately by [fault injection](../reference/gvisor.md#m5-cleanup-fault-verification) on disposable runners. During M2 development, real defects produced it before they were fixed; the [gVisor reference](../reference/gvisor.md#hosted-amd64-feasibility) records those runs.

What to do:
1. Stop sending work to that host.
2. Inspect it: workload cgroups under the configured parent, mounts and files under the scratch directory, leftover `runsc` processes.
3. Restart the service only after the host is clean. Removing leftovers does not release the charged slots, by design. `isolyn serve` exits non-zero and reports `quarantined=N` on shutdown.

The charged slots are held in the engine's memory. A restarted engine starts with none and does not look for leftovers from the previous process, so the restart itself proves nothing about the host. The same applies after a crash or a forced stop: inspect the host before starting Isolyn again.

## Building and installing

- **`cargo install isolyn` builds no binary.** The binary needs the `cli` feature: `cargo install isolyn --version 0.1.1 --locked --features cli`.
- **The first build takes minutes.** It compiles Wasmtime and Cranelift. That is expected.
- **Rust too old.** Isolyn needs Rust 1.95 or later (`rust-version`). Update with `rustup update stable`.
- **The archive does not run.** The Linux archives need glibc 2.34 or later. They were verified on Ubuntu 22.04 and 24.04, on AMD64 and ARM64. On other distributions, install from crates.io. See [platforms and compatibility](compatibility.md).
- **`sha256sum -c SHA256SUMS` reports `FAILED`.** Do not use the archive. Download it again from the release page, and compare `SHA256SUMS` with the digests in the [M6 acceptance report](../records/m6/M6_ACCEPTANCE.md).
- **No `wasm32-wasip1` target.** `rustup target add wasm32-wasip1`.

## Workloads that behave differently under Isolyn

- **A workload prints nothing, or fails reading a file or an environment variable.** Wasmtime workloads get stdin, stdout and stderr only: no arguments, environment variables, preopened files or sockets. Pass everything on stdin. [E1](../../examples/agent-tools/README.md)'s `fetch_url` and [E2](../../examples/plugin-host/README.md)'s `misbehave state` show the errors a guest then sees: `No such file or directory (os error 44)` and `operation not supported on this platform`.
- **Network calls fail in a gVisor workload.** The gVisor profile has a private loopback interface and no external network. A request that requires `network: denied` cannot run on gVisor; Wasmtime provides total denial.
- **A native binary is refused with `expected a static Linux AMD64 ELF executable`.** The gVisor runtime needs static, non-PIE executables. With Rust: `RUSTFLAGS="-C target-feature=+crt-static -C relocation-model=static" cargo build --release --target x86_64-unknown-linux-musl`.
- **Startup takes a while with many artifacts.** Every module is compiled for every worker before the service accepts requests, at 49–113 ms per module on hosted runners ([M5 §1.4](../performance/m5-competitive.md#14-setup-and-compilation)). There is no compilation cache, so every restart pays it again.

## gVisor operator issues seen in CI

- **The staged runtime cannot execute.** In run 48693440092 the hosted runner refused to execute the runtime staged under `/run`. The workflow now stages under `/var/lib` and refuses a stage filesystem mounted `noexec` ([native workflow](../../.github/workflows/gvisor-native.yml)). Keep the runtime directory on a filesystem that allows execution.
- **Cleanup reports a remaining mount, or the cgroup cannot be removed.** These were the failure modes found and fixed during M2, and later injected deliberately in M5. The [gVisor reference](../reference/gvisor.md#native-verification) records each run.

## Still stuck

Ask in [GitHub Discussions](https://github.com/aamirabid-org/isolyn/discussions), or open an issue with the command, the full message, `isolyn --version`, your OS and architecture ([SUPPORT.md](../../SUPPORT.md)). Report anything that looks like an isolation failure privately, as [SECURITY.md](../../SECURITY.md) describes, never in a public issue.
