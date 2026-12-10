#!/bin/sh
set -eu

if [ "$#" -gt 2 ]; then
    echo "Usage: $0 [linux/arm64|linux/amd64] [all|standard|adversarial]" >&2
    exit 2
fi

platform=${1:-}
if [ -z "$platform" ]; then
    case "$(uname -m)" in
        arm64|aarch64) platform=linux/arm64 ;;
        x86_64|amd64) platform=linux/amd64 ;;
        *) echo "Unsupported host architecture. Specify linux/arm64 or linux/amd64." >&2; exit 2 ;;
    esac
fi
case "$platform" in
    linux/arm64|linux/amd64) ;;
    *) echo "Unsupported platform: $platform" >&2; exit 2 ;;
esac

suite=${2:-all}
case "$suite" in
    all|standard|adversarial) ;;
    *) echo "Unknown test suite: $suite" >&2; exit 2 ;;
esac

if ! command -v docker >/dev/null 2>&1; then
    echo "Docker CLI is unavailable. Start Docker Desktop or use a disposable Linux Docker host." >&2
    exit 1
fi
limits=$(docker info --format '{{.OSType}} {{.CPUCfsQuota}} {{.MemoryLimit}} {{.SwapLimit}} {{.PidsLimit}}')
if [ "$limits" != "linux true true true true" ]; then
    echo "The Docker daemon must be Linux with CPU quota, memory, swap, and PID limits available." >&2
    exit 1
fi

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
scratch=$(mktemp -d)
image_id="$scratch/image-id"
trap 'rm -f "$image_id"; rmdir "$scratch"' EXIT

# Docker can inject proxy settings from the operator's client config.
docker_without_proxies() {
    option=$1
    subject=$2
    shift 2
    for variable in HTTP_PROXY HTTPS_PROXY FTP_PROXY ALL_PROXY NO_PROXY \
        http_proxy https_proxy ftp_proxy all_proxy no_proxy; do
        set -- "$@" "$option" "$variable="
    done
    docker "$@" "$subject"
}

run_suite() {
    target=$1
    memory=$2
    pids=$3
    shift 3

    echo "Building $target for $platform"
    docker_without_proxies --build-arg "$root" buildx build --load --provenance=false \
        --progress plain --platform "$platform" --target "$target" \
        --iidfile "$image_id" --file "$root/Dockerfile.test"

    echo "Running $target on $platform"
    docker_without_proxies --env "$(cat "$image_id")" run --rm --pull=never \
        --platform "$platform" --network none --user 65534:65534 \
        --cap-drop ALL --security-opt no-new-privileges \
        --cpus 2 --memory "$memory" --memory-swap "$memory" --pids-limit "$pids" "$@"
}

if [ "$suite" = all ] || [ "$suite" = standard ]; then
    run_suite standard 5g 128
fi
if [ "$suite" = all ] || [ "$suite" = adversarial ]; then
    run_suite adversarial 512m 64 --read-only --env ISOLYN_DISPOSABLE_LINUX=1
fi
