#!/usr/bin/env bash
set -euo pipefail

stage=${1:?expected the root-owned verification stage}
mode=${2:-verify}
test "$(id -u)" = 0
test "$(uname -m)" = x86_64
test "$(stat -fc %T /sys/fs/cgroup)" = cgroup2fs
test "$(readlink /proc/self/ns/net)" != "$(readlink /proc/1/ns/net)"
test "$(readlink /proc/self/ns/mnt)" != "$(readlink /proc/1/ns/mnt)"
test "$(ip -o link show | awk -F': ' '{print $2}')" = lo

IFS=: read -r hierarchy controllers subgroup < /proc/self/cgroup
test "$hierarchy" = 0
test -z "$controllers"
case "$subgroup" in
    /system.slice/isolyn-native-*.service/supervisor) ;;
    *) echo "Expected a dedicated delegated verification service" >&2; exit 1 ;;
esac
cgroup="/sys/fs/cgroup/${subgroup%/supervisor}"
test -z "$(cat "$cgroup/cgroup.procs")"
for controller in cpu memory pids; do
    grep -qw "$controller" "$cgroup/cgroup.controllers"
done
printf '+cpu +memory +pids\n' > "$cgroup/cgroup.subtree_control"
for controller in cpu memory pids; do
    grep -qw "$controller" "$cgroup/cgroup.subtree_control"
done
test -w "$cgroup/cgroup.kill"
printf 'Delegation: %s\n' "$cgroup"
cat "$cgroup/cgroup.subtree_control"

export ISOLYN_DISPOSABLE_LINUX=1
export ISOLYN_RUNSC_DIR="$stage/release"
export ISOLYN_GVISOR_SCRATCH="$stage/scratch"
export ISOLYN_GVISOR_CGROUP="$cgroup"
export ISOLYN_NATIVE_FIXTURE="$stage/echo"
export ISOLYN_NATIVE_PROBE="$stage/probe"
export ISOLYN_CGROUP_PRESSURE="$stage/cgroup-pressure"
export ISOLYN_NATIVE_BENCHMARK="$stage/matched.csv"
export ISOLYN_NATIVE_SERVICE="$stage/service.csv"
export ISOLYN_NATIVE_CONCURRENCY="$stage/concurrency.csv"
export TOKIO_WORKER_THREADS=2

# Configuration for the example workloads as static executables on gVisor,
# used by the cross-runtime comparison and by the native soak.
examples="$stage/examples"
{
    printf '[policy]\npriority = ["gvisor"]\nallow_sandbox_loopback = true\n\n'
    printf '[admission]\nmax_in_flight = 2\nmax_queued = 4\n\n'
    printf '[limits]\ntimeout_ms = 10000\nmemory_bytes = 134217728\noutput_bytes = 65536\n\n'
    printf '[defaults]\ntimeout_ms = 5000\nmemory_bytes = 67108864\noutput_bytes = 65536\n\n'
    printf '[gvisor]\nworkers = 2\nrunsc_dir = "%s"\nscratch = "%s"\ncgroup_parent = "%s"\n\n' \
        "$ISOLYN_RUNSC_DIR" "$ISOLYN_GVISOR_SCRATCH" "$cgroup"
    printf '[service]\nlisten = "127.0.0.1:0"\n'
    for binary in csv_to_json primes order_router; do
        name=${binary//_/-}
        printf '\n[[artifacts]]\nname = "%s"\nruntime = "gvisor"\npath = "%s"\nsha256 = "%s"\n' \
            "$name" "$binary" "$(sha256sum "$examples/native/$binary" | cut -d' ' -f1)"
        printf '\n[[workloads]]\nname = "%s"\nvariants = ["%s"]\n' "$name" "$name"
    done
} > "$examples/native/isolyn.toml"

# Workload cgroups, scratch entries, scratch mounts and processes in this
# service. The soak and the E3 example must leave them as they found them.
snapshot() {
    printf 'workload_cgroups %s\n' "$(find "$cgroup" -mindepth 1 -maxdepth 1 -type d ! -name supervisor | wc -l)"
    printf 'scratch_entries %s\n' "$(find "$ISOLYN_GVISOR_SCRATCH" -mindepth 1 -maxdepth 1 | wc -l)"
    printf 'scratch_mounts %s\n' "$(grep -c " $ISOLYN_GVISOR_SCRATCH" /proc/self/mountinfo || true)"
    # Every process in the delegated tree except this script's shells and
    # the snapshot's own tools.
    printf 'processes %s\n' "$(cat "$cgroup"/*/cgroup.procs | while read -r pid; do
        cat "/proc/$pid/comm" 2>/dev/null || true
    done | grep -cvE '^(bash|cat|find|grep|sort|wc)$' || true)"
}

if [ "$mode" = example-e3 ]; then
    # Example E3 (examples/job-worker) in its mixed configuration: Wasmtime and
    # gVisor behind one service. It runs once with the binary built from this
    # revision and once with the published release binary staged by the
    # workflow after its SHA256SUMS check.
    python3 "$stage/job-worker/make-config.py" mixed "$examples/wasm" "$examples/native" \
        "$ISOLYN_RUNSC_DIR" "$ISOLYN_GVISOR_SCRATCH" "$cgroup"
    before=$(snapshot)
    for binary in "$stage/isolyn" "$stage/isolyn-release"; do
        echo "== example E3, mixed mode, $("$binary" --version)"
        python3 "$stage/job-worker/worker.py" --isolyn "$binary" \
            --config "$examples/wasm/job-worker-mixed.toml" --mode mixed --check
    done
    after=$(snapshot)
    printf 'before\n%s\nafter\n%s\n' "$before" "$after"
    test "$before" = "$after" || { echo "example E3 left sandbox state behind" >&2; exit 1; }
    exit
fi

if [ "$mode" = soak ]; then
    mkdir -p "$stage/soak"
    before=$(snapshot)
    status=0
    python3 "$stage/soak.py" --binary "$stage/isolyn" --config "$examples/native/isolyn.toml" \
        --duration "${3:?soak seconds}" --rate "${4:?soak rate}" --seed "${5:?soak seed}" \
        --out "$stage/soak" || status=$?
    after=$(snapshot)
    printf 'before\n%s\nafter\n%s\n' "$before" "$after" | tee "$stage/soak/snapshots.txt"
    test "$before" = "$after" || { echo "the soak left sandbox state behind" >&2; exit 1; }
    exit "$status"
fi

if [ "$mode" = nsjail ]; then
    # docs/records/m5/M5_C1_COMPETITORS.md: nsjail and Isolyn's gVisor profile under the
    # same delegated cgroup, with the same static executables and inputs.
    python3 "$stage/nsjail_bench.py" --stage "$stage" --cgroup "$cgroup" \
        --rounds "${3:?rounds}" --samples "${4:?samples}" --out "$stage/nsjail-results"
    exit
fi

if [ "$mode" = isolyn-round ]; then
    # One Isolyn round of the OpenSandbox comparison; OpenSandbox runs on the
    # host between these rounds.
    python3 "$stage/isolyn_round.py" --stage "$stage" --cgroup "$cgroup" \
        --round "${3:?round}" --samples "${4:?samples}" --out "$stage/osb-isolyn"
    exit
fi

# This address is reachable only inside the verifier's private namespace.
ip addr add 192.0.2.2/32 dev lo scope host
trap 'ip addr del 192.0.2.2/32 dev lo' EXIT
ISOLYN_NATIVE_DIAGNOSTICS=1 "$stage/native-tests" --ignored --nocapture --test-threads=1
ip addr del 192.0.2.2/32 dev lo
trap - EXIT
ISOLYN_BIN="$stage/isolyn" "$stage/interface-tests" --ignored native:: --skip native_service_overhead_benchmark --nocapture --test-threads=1
# Run 48698071331 saw one disconnect whose capacity was not released within
# 10 s. Repeat that test with the service's lifecycle diagnostics enabled.
for attempt in 1 2 3 4 5; do
    echo "disconnect repeat $attempt"
    ISOLYN_NATIVE_DIAGNOSTICS=1 ISOLYN_BIN="$stage/isolyn" "$stage/interface-tests" --ignored --exact \
        native::native_http_matches_cli_and_cancels_on_disconnect --nocapture --test-threads=1 2>&1 \
        | grep -E '^(test |thread |capacity|service log|isolyn:|  guest|  cgroup\.events|native lifecycle (before cgroup kill|after runtime delete))|released|panicked' || true
    test "${PIPESTATUS[0]}" = 0
done

compare() {
    for runtime in wasm native; do
        printf '%b' "$2" | "$stage/isolyn" run --config "$examples/$runtime/isolyn.toml" --workload "$1" \
            > "$examples/$runtime/$1.json" || { cat "$examples/$runtime/$1.json"; exit 1; }
    done
    python3 - "$examples/wasm/$1.json" "$examples/native/$1.json" <<'PY'
import base64
import json
import sys

wasm, native = (json.load(open(path)) for path in sys.argv[1:])
assert wasm["decision"]["selected"] == "wasmtime", wasm["decision"]
assert native["decision"]["selected"] == "gvisor", native["decision"]
assert wasm["outcome"] == native["outcome"] == "succeeded", (wasm, native)
assert wasm["stdout_base64"] == native["stdout_base64"], (wasm, native)
size = len(base64.b64decode(native["stdout_base64"]))
print(f"{native['workload']}: same {size}-byte output on wasmtime ({wasm['elapsed_us']} us) "
      f"and gvisor ({native['elapsed_us']} us)")
PY
}
compare csv-to-json 'sku,qty\nA-1,3\nB-2,0.5\n'
compare primes '1000000\n'
compare order-router '{"id":"o-1","total":5,"country":"US","items":[]}\n'

"$stage/native-bench" --ignored --exact gvisor::launcher::tests::matched_runsc_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_BENCHMARK"
"$stage/native-bench" --ignored --exact gvisor::launcher::tests::concurrent_runsc_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_CONCURRENCY"
ISOLYN_BIN="$stage/isolyn" "$stage/interface-tests" --ignored --exact native::native_service_overhead_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_SERVICE"
