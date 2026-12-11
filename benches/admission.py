"""Admission contention of `isolyn serve` under open-loop load.

    python3 benches/admission.py --binary target/release/isolyn \
        --config examples/workloads/target/wasm32-wasip1/release/isolyn.toml \
        --seconds 30 --seed 1 --out admission

Measures the median service time of one `primes` request with a single
client, derives capacity as max_in_flight / service time, then offers
Poisson arrivals at 0.5x, 1x and 2x that capacity for --seconds each. Every
request records its HTTP status, result, admission_us and latency.
/v1/health is sampled every 10 ms during the load.

Writes requests.csv, health.csv and summary.txt to --out. Exits non-zero if
in_flight or queued ever exceed the configured bounds, or a request ends in
anything other than succeeded, queue_full or timed_out.
"""

import argparse
import base64
import csv
import json
import os
import random
import statistics
import sys
import threading
import time
import tomllib
from concurrent.futures import ThreadPoolExecutor

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from soak import Service  # noqa: E402

INPUT = b"2000000"
TIMEOUT_MS = 1000
LOADS = (0.5, 1.0, 2.0)
EXPECTED = {"succeeded", "queue_full", "timed_out"}


def execute(service):
    document = {
        "workload": "primes",
        "input_base64": base64.b64encode(INPUT).decode(),
        "limits": {"timeout_ms": TIMEOUT_MS},
    }
    began = time.monotonic()
    status, body = service.request("POST", "/v1/executions", json.dumps(document).encode())
    latency = time.monotonic() - began
    if status == 200:
        return status, body["outcome"], body.get("admission_us"), latency
    return status, body["error"]["code"], None, latency


def watch(service, stop, samples, started):
    while not stop.is_set():
        _, health = service.request("GET", "/v1/health")
        samples.append((round(time.monotonic() - started, 3), health["in_flight"], health["queued"]))
        stop.wait(0.01)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--config", required=True)
    parser.add_argument("--seconds", type=int, default=30)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    os.makedirs(args.out, exist_ok=True)
    with open(args.config, "rb") as data:
        admission = tomllib.load(data)["admission"]
    max_in_flight, max_queued = admission["max_in_flight"], admission["max_queued"]
    rng = random.Random(args.seed)

    service = Service(args.binary, args.config)
    failures = []
    rows, health = [], []
    try:
        for _ in range(10):
            execute(service)  # warm-up
        alone = [execute(service) for _ in range(50)]
        assert all(r[1] == "succeeded" for r in alone), alone
        service_time = statistics.median(r[3] for r in alone)
        capacity = max_in_flight / service_time
        started = time.monotonic()
        stop = threading.Event()
        sampler = threading.Thread(target=watch, args=(service, stop, health, started))
        sampler.start()
        try:
            for load in LOADS:
                rate = load * capacity
                end = time.monotonic() + args.seconds
                next_at = time.monotonic()
                futures = []
                with ThreadPoolExecutor(max_workers=64) as pool:
                    while next_at < end:
                        offset = next_at - started
                        futures.append((offset, pool.submit(execute, service)))
                        next_at += rng.expovariate(rate)
                        time.sleep(max(0, next_at - time.monotonic()))
                    for offset, future in futures:
                        status, result, admission_us, latency = future.result()
                        rows.append((load, round(offset, 4), status, result, admission_us, round(latency, 5)))
        finally:
            stop.set()
            sampler.join()
    finally:
        code = service.stop()

    with open(f"{args.out}/requests.csv", "w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["load", "t", "status", "result", "admission_us", "latency_s"])
        writer.writerows(rows)
    with open(f"{args.out}/health.csv", "w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(["t", "in_flight", "queued"])
        writer.writerows(health)

    lines = [
        f"bounds: max_in_flight={max_in_flight} max_queued={max_queued}",
        f"single-client service time: median {service_time * 1000:.2f} ms; "
        f"capacity {capacity:.1f} requests/s",
    ]
    for load in LOADS:
        batch = [r for r in rows if r[0] == load]
        counts = {result: sum(1 for r in batch if r[3] == result) for result in sorted({r[3] for r in batch})}
        admitted = sorted(r[4] for r in batch if r[4] is not None)
        if admitted:
            p = lambda q: admitted[min(len(admitted) - 1, int(q * len(admitted)))]
            waits = f"admission_us p50 {p(0.5)} p95 {p(0.95)} p99 {p(0.99)} max {admitted[-1]}"
        else:
            waits = "no admitted requests"
        succeeded = [r[5] for r in batch if r[3] == "succeeded"]
        latency = f"latency p50 {statistics.median(succeeded) * 1000:.2f} ms" if succeeded else ""
        lines.append(
            f"load {load:.1f}x ({load * capacity:.1f}/s offered): {len(batch)} requests "
            f"{counts}; queue_full rate {counts.get('queue_full', 0) / max(1, len(batch)):.1%}; "
            f"{waits}; {latency}"
        )
        unexpected = {k: v for k, v in counts.items() if k not in EXPECTED}
        if unexpected:
            failures.append(f"load {load}: unexpected results {unexpected}")
    peak_in_flight = max(h[1] for h in health)
    peak_queued = max(h[2] for h in health)
    lines.append(f"health: {len(health)} samples; peak in_flight {peak_in_flight}, peak queued {peak_queued}")
    if peak_in_flight > max_in_flight or peak_queued > max_queued:
        failures.append(f"admission bound exceeded: in_flight {peak_in_flight}, queued {peak_queued}")
    if code != 0:
        failures.append(f"service exited with {code}")
    lines += [f"FAIL: {f}" for f in failures] or ["PASS"]
    with open(f"{args.out}/summary.txt", "w") as stream:
        stream.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
