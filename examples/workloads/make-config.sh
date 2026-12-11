#!/bin/sh
# Writes DIR/isolyn.toml for the example workloads built into DIR, pinning
# each artifact to the digest of the file there. Rerun after every rebuild.
#   sh make-config.sh target/wasm32-wasip1/release
set -eu
dir=${1:?usage: make-config.sh ARTIFACT_DIR}
if command -v sha256sum > /dev/null; then hash="sha256sum"; else hash="shasum -a 256"; fi
digest() { $hash "$dir/$1" | cut -d' ' -f1; }
cat > "$dir/isolyn.toml" <<CONFIG
[policy]
priority = ["wasmtime"]
requirements = { network = "denied", host_filesystem = "denied" }

[admission]
max_in_flight = 2
max_queued = 2

[limits]
timeout_ms = 3000
memory_bytes = 67108864
output_bytes = 65536

[defaults]
timeout_ms = 2000
memory_bytes = 33554432
output_bytes = 65536

[wasmtime]
workers = 2

[service]
listen = "127.0.0.1:7340"

[[artifacts]]
name = "csv-to-json"
runtime = "wasmtime"
path = "csv_to_json.wasm"
sha256 = "$(digest csv_to_json.wasm)"

[[artifacts]]
name = "primes"
runtime = "wasmtime"
path = "primes.wasm"
sha256 = "$(digest primes.wasm)"

[[artifacts]]
name = "order-router"
runtime = "wasmtime"
path = "order_router.wasm"
sha256 = "$(digest order_router.wasm)"

[[workloads]]
name = "csv-to-json"
variants = ["csv-to-json"]

[[workloads]]
name = "primes"
variants = ["primes"]

[[workloads]]
name = "order-router"
variants = ["order-router"]
CONFIG
echo "wrote $dir/isolyn.toml"
