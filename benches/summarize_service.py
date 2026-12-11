"""Summarize benches/service.rs output: nearest-rank latency percentiles,
median paired differences against the library path, and median batch
throughput."""

import csv
import math
import statistics
import sys
from collections import defaultdict

PATHS = ("library", "http_persistent", "http_fresh")


def percentile(values, fraction):
    return sorted(values)[math.ceil(len(values) * fraction) - 1]


def main(path):
    latency = defaultdict(dict)
    batches = defaultdict(list)
    with open(path, newline="") as stream:
        for row in csv.DictReader(stream):
            elapsed = int(row["elapsed_ns"])
            if row["mode"] == "latency":
                latency[row["path"]][int(row["trial"])] = elapsed
            else:
                batches[row["path"]].append(int(row["executions"]) / (elapsed / 1e9))

    print("Path               p50 µs     p95 µs     p99 µs   paired Δ p50 µs   runs/s")
    library = latency["library"]
    for name in PATHS:
        samples = latency[name]
        assert set(samples) == set(library) and len(samples) > 0, name
        values = [ns / 1000 for ns in samples.values()]
        delta = statistics.median(samples[t] - library[t] for t in samples) / 1000
        print(
            f"{name:<16} {percentile(values, 0.5):9.2f}  {percentile(values, 0.95):9.2f}"
            f"  {percentile(values, 0.99):9.2f}  {delta:+16.2f}  {statistics.median(batches[name]):9.1f}"
        )


if __name__ == "__main__":
    main(sys.argv[1])
