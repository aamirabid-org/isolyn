# Examples

Maintained versions of the [evaluation guide](../docs/guide/evaluation-guide.md) examples. CI builds and runs them.

- `workloads/` holds three WASI guest programs: CSV-to-JSON conversion, a prime sieve that exercises memory and time limits, and order-event routing. It is a standalone package built for `wasm32-wasip1`, not part of the Isolyn crate.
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
