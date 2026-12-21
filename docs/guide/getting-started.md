# Getting started

This page takes you from nothing to a first execution with Isolyn 0.1.1 in a few minutes. You install the published release, run a pinned WebAssembly workload from the CLI and over HTTP, and read the result. It then points you to the [integration examples](examples.md) and the [hands-on evaluation guide](evaluation-guide.md).

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. The Wasmtime runtime shares the host process, and gVisor needs a prepared Linux AMD64 worker. Read the [limitations](limitations.md) and the [threat model](../security/threat-model.md) before relying on it.

## 1. Choose how to install

| You have | Install with | Runtimes available |
|---|---|---|
| Linux AMD64 or ARM64 with glibc 2.34 or later (Ubuntu 22.04 and 24.04 are verified) | [The release archive](#2a-release-archive-linux) | Wasmtime. On AMD64 only, gVisor too, on a host [prepared for it](../reference/gvisor.md#operator-boundary). |
| Rust 1.95 or later on Linux or macOS | [`cargo install` from crates.io](#2b-cratesio) | Wasmtime. gVisor as above. |
| A Rust application | [The library](#5-use-the-library) | Wasmtime, and gVisor as above |

There is no macOS binary. On macOS, install from crates.io. Wasmtime works there, and gVisor is refused. See [platforms and compatibility](compatibility.md).

## 2a. Release archive (Linux)

The archive contains the binary, a pinned example configuration and its `echo.wasm`. Every command below is run in CI on fresh Ubuntu 24.04 AMD64 and ARM64 runners (`published.yml`).

<!-- verify: archive -->
```sh
target="$(uname -m)-unknown-linux-gnu"
base=https://github.com/aamirabid-org/isolyn/releases/download/v0.1.1
curl -fsSLO "$base/isolyn-0.1.1-$target.tar.gz"
curl -fsSLO "$base/SHA256SUMS"
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf "isolyn-0.1.1-$target.tar.gz"
cd "isolyn-0.1.1-$target"
./isolyn --version
./isolyn check --config examples/isolyn.toml
printf 'hello' | ./isolyn run --config examples/isolyn.toml --workload echo
```

`sha256sum -c` must print `OK` for the archive. Each archive also has a build provenance attestation, which the GitHub CLI can check: `gh attestation verify "isolyn-0.1.1-$target.tar.gz" --repo aamirabid-org/isolyn`. The SHA-256 of every release file is recorded in the [0.1.1 maintenance record](../records/m7/M7_SECURITY_MAINTENANCE_0.1.1.md).

## 2b. crates.io

The binary is behind the `cli` feature. The first build compiles Wasmtime and takes a few minutes. The example configuration and `echo.wasm` come from the repository at the `v0.1.1` tag. The configuration pins `echo.wasm` by digest, so a different file is refused.

<!-- verify: crate -->
```sh
cargo install isolyn --version 0.1.1 --locked --features cli
isolyn --version
mkdir -p isolyn-start && cd isolyn-start
base=https://raw.githubusercontent.com/aamirabid-org/isolyn/v0.1.1/docs/api/examples
curl -fsSLO "$base/isolyn.toml"
curl -fsSLO "$base/echo.wasm"
isolyn check --config isolyn.toml
printf 'hello' | isolyn run --config isolyn.toml --workload echo
```

From here on, the commands are written for the crates.io install. With the archive, use `./isolyn` and `examples/isolyn.toml`.

## 3. Read the result

`isolyn check` validates the configuration, then reads and compiles every artifact, and prints each runtime's limits and each workload's pinned digest. It exits 2 on any problem, before anything runs.

`isolyn run` prints one JSON result:

```json
{"admission_us":1,"artifact_sha256":"66d22027971d228273650dac6e422682f84caa7b287b3cc71a809b192482cec1",
 "decision":{"candidates":[{"runtime":"wasmtime","status":"selected"},{"runtime":"gvisor","status":"disabled_by_policy"}],"selected":"wasmtime"},
 "elapsed_us":380,"execution_id":"18f1930a6d045968-1","exit_code":0,"outcome":"succeeded",
 "stderr_base64":"","stderr_truncated":false,"stdout_base64":"aGVsbG8=","stdout_truncated":false,"workload":"echo"}
```

Line breaks were added for this page. Your `execution_id` and timings will differ.

| Field | Meaning |
|---|---|
| `outcome` | `succeeded`, `guest_failed`, `timed_out`, `cancelled`, `resource_exhausted` or `infrastructure_error` |
| `decision` | Which runtime ran the request and why each candidate was or was not chosen. Here gVisor is `disabled_by_policy`: the example policy allows Wasmtime only. |
| `artifact_sha256` | The digest of the module that ran |
| `stdout_base64`, `stderr_base64` | The guest's output (`aGVsbG8=` is `hello`), with `*_truncated` set if it exceeded `output_bytes` |
| `admission_us`, `elapsed_us` | Time to get a worker, and total time from submission |

The exit status is 0 for `succeeded`, 1 for any other outcome, 2 for a configuration or usage error, and 3 when the request was refused before it ran. Refusals print an `error` object with a stable `code`. Try one:

```sh
printf 'hello' | isolyn run --config isolyn.toml --workload echo --runtime gvisor
```

It prints `no_eligible_runtime` and exits 3. The example policy does not allow gVisor, so the request is refused rather than run elsewhere. The [API reference](../reference/api.md#errors) lists every code, and [troubleshooting](troubleshooting.md) says what to do about each.

## 4. Call it over HTTP

`isolyn serve` runs the same engine behind a loopback HTTP API. It has no authentication, and it refuses to listen on anything but a loopback address. In one terminal:

```sh
isolyn serve --config isolyn.toml
```

In another:

```sh
curl -s http://127.0.0.1:7340/v1/health
curl -s -X POST http://127.0.0.1:7340/v1/executions \
  -H 'Content-Type: application/json' \
  -d '{"workload":"echo","input_base64":"aGVsbG8=","limits":{"timeout_ms":500}}'
```

The response has the same shape as the `isolyn run` result. Stop the service with `Ctrl-C`. It cancels in-flight work, waits for cleanup, and exits 0 only if every slot drained. Ready-made clients in curl, Python and Node.js are in the [API client examples](../reference/api-examples.md).

## 5. Use the library

In a Rust application, depend on the library without the `cli` feature:

```sh
cargo add isolyn@=0.1.1
```

The managed engine takes registered, digest-pinned artifacts, a policy and a bounded worker pool. It returns the same outcomes as the CLI. [`examples/embed.rs`](../../examples/embed.rs) is a short program. Example [E2](../../examples/plugin-host/README.md) is a complete plugin host with its own lockfile. The full API is on [docs.rs](https://docs.rs/isolyn/0.1.1).

## 6. Run your own workload

A Wasmtime workload is a WASI Preview 1 command. It reads stdin, writes stdout and stderr, and reports through its exit code. It gets no arguments, environment variables, files, sockets or blocking clock waits. With Rust:

```sh
rustup target add wasm32-wasip1
cargo build --release --target wasm32-wasip1
shasum -a 256 target/wasm32-wasip1/release/YOUR_TOOL.wasm   # or sha256sum
```

Add it to a configuration as an `[[artifacts]]` entry with that digest, and add a `[[workloads]]` entry that names it. Every key is described in the [configuration reference](../reference/api.md#configuration). The [evaluation guide](evaluation-guide.md) walks through three workloads step by step.

## Next steps

- [Integration examples](examples.md): agent tools (E1), a plugin host (E2), and a job worker on WebAssembly and gVisor (E3).
- [Troubleshooting](troubleshooting.md): real error messages and what to do about them.
- [Execution contract](../reference/execution-contract.md): exactly what each runtime guarantees.
- [Reproducing the benchmarks](../performance/reproduce.md).
