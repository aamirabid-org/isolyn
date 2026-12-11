#!/usr/bin/env bash
set -euo pipefail

stage=${1:?expected the root-owned verification stage}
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
export ISOLYN_CGROUP_PRESSURE="$stage/cgroup-pressure"
export ISOLYN_NATIVE_BENCHMARK="$stage/matched.csv"
export ISOLYN_NATIVE_SERVICE="$stage/service.csv"
export ISOLYN_NATIVE_CONCURRENCY="$stage/concurrency.csv"
export TOKIO_WORKER_THREADS=2

# This address is reachable only inside the verifier's private namespace.
ip addr add 192.0.2.2/32 dev lo scope host
trap 'ip addr del 192.0.2.2/32 dev lo' EXIT
ISOLYN_NATIVE_DIAGNOSTICS=1 "$stage/native-tests" --ignored --nocapture --test-threads=1
ip addr del 192.0.2.2/32 dev lo
trap - EXIT
ISOLYN_BIN="$stage/isolyn" "$stage/interface-tests" --ignored native:: --skip native_service_overhead_benchmark --nocapture --test-threads=1
"$stage/native-bench" --ignored --exact gvisor::launcher::tests::matched_runsc_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_BENCHMARK"
"$stage/native-bench" --ignored --exact gvisor::launcher::tests::concurrent_runsc_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_CONCURRENCY"
ISOLYN_BIN="$stage/isolyn" "$stage/interface-tests" --ignored --exact native::native_service_overhead_benchmark --test-threads=1
test -s "$ISOLYN_NATIVE_SERVICE"
