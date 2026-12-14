# Examples

> **Experimental.** Isolyn has not been independently security reviewed and is not intended for hostile multi-tenant production use. See the [limitations](../docs/guide/limitations.md).

## Integration examples

Complete, independently runnable integrations. Each README covers architecture, prerequisites, commands, expected results, a "Why Isolyn here" section and its limitations. CI runs the README commands marked for verification as written; E3's gVisor (`mixed`) mode is verified separately and is pending. See the [walkthrough](../docs/guide/examples.md).

- [`agent-tools/`](agent-tools/README.md) (E1): tool execution for AI agents. A Python standard-library runner calls registered WASI tools on untrusted input over the loopback HTTP API.
- [`plugin-host/`](plugin-host/README.md) (E2): a Rust application that runs operator-approved WASI plugins through the library, pinned to `isolyn = "=0.1.0"`.
- [`job-worker/`](job-worker/README.md) (E3): a job-queue worker that runs WebAssembly and native Linux jobs with bounded admission and backpressure, optionally on gVisor (native verification of that mode pending).

## Evaluation guide examples

Maintained versions of the [evaluation guide](../docs/guide/evaluation-guide.md) examples. CI builds and runs them.

- `workloads/` holds three WASI guest programs: CSV-to-JSON conversion, a prime sieve that exercises memory and time limits, and order-event routing. It is a standalone package built for `wasm32-wasip1`, not part of the Isolyn crate. E3 uses the same programs.
- `workloads/make-config.sh` writes an operator configuration that pins the built artifacts by digest.
- `embed.rs` embeds the library. It registers the workloads, runs two in parallel, cancels one, and shows a policy rejection.

```sh
rustup target add wasm32-wasip1
(cd examples/workloads && cargo build --release --target wasm32-wasip1)
dir=examples/workloads/target/wasm32-wasip1/release
sh examples/workloads/make-config.sh "$dir"

cargo run --release --example embed -- "$dir"
cargo run --release --features cli -- check --config "$dir/isolyn.toml"
printf 'sku,qty\nA-1,3\n' | cargo run --release --features cli -- run --config "$dir/isolyn.toml" --workload csv-to-json
```
