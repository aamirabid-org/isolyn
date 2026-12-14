#!/bin/sh
# Records the operator's approval of the plugins built into DIR: writes
# DIR/plugins.sha256 with the digest of each plugin file there. Only files
# listed there are loaded, and only if their bytes still match.
#   sh approve.sh plugins/target/wasm32-wasip1/release
set -eu
dir=${1:?usage: approve.sh PLUGIN_DIR}
if command -v sha256sum > /dev/null; then hash="sha256sum"; else hash="shasum -a 256"; fi
(cd "$dir" && $hash word_count.wasm redact.wasm misbehave.wasm > plugins.sha256)
cat "$dir/plugins.sha256"
