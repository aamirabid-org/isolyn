#!/bin/sh
# Calls a running `isolyn serve` with curl. Set ISOLYN_URL to override the address.
set -eu
url=${ISOLYN_URL:-http://127.0.0.1:7340}

curl --silent --show-error --fail-with-body "$url/v1/health"

input=$(printf 'hello from curl' | base64 | tr -d '\n')
curl --silent --show-error --fail-with-body \
    --header 'Content-Type: application/json' \
    --data "{\"workload\":\"echo\",\"input_base64\":\"$input\",\"limits\":{\"timeout_ms\":500}}" \
    "$url/v1/executions"

# A rejection carries a stable error code; --fail-with-body exits non-zero.
curl --silent --show-error --fail-with-body \
    --header 'Content-Type: application/json' \
    --data '{"workload":"echo","runtime":"gvisor"}' \
    "$url/v1/executions" || echo "rejected as expected (exit $?)"
