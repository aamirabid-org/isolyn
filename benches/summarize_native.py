"""Summarise the native service and concurrency benchmarks.

Usage: summarize_native.py SERVICE_CSV CONCURRENCY_CSV

Checks that every expected sample is present and prints medians. The
service CSV holds one fresh-sandbox execution per row through the library,
a persistent HTTP connection and a fresh HTTP connection. The concurrency
CSV holds the wall time of a batch of executions per path and client count.
"""

import csv
import statistics
import sys

SERVICE_PATHS = ("library", "http_persistent", "http_fresh")
SERVICE_TRIALS = 120
CONCURRENCY_PATHS = (("engine", 1), ("engine", 2), ("direct_launcher", None))
CONCURRENCY_LEVELS = (1, 2, 4)
CONCURRENCY_TRIALS = 3


def read(path):
    with open(path, newline="") as data:
        return list(csv.DictReader(data))


def service(rows):
    assert len(rows) == len(SERVICE_PATHS) * SERVICE_TRIALS, len(rows)
    medians = {}
    for path in SERVICE_PATHS:
        samples = {int(r["trial"]): int(r["elapsed_ns"]) for r in rows if r["path"] == path}
        assert set(samples) == set(range(1, SERVICE_TRIALS + 1)), path
        assert min(samples.values()) > 0, path
        values = sorted(samples.values())
        medians[path] = statistics.median(values)
        p95 = values[int(0.95 * (len(values) - 1))]
        print(
            f"service {path}: median {medians[path] / 1e6:.3f} ms, "
            f"p95 {p95 / 1e6:.3f} ms over {len(values)} fresh sandboxes"
        )
    for path in ("http_persistent", "http_fresh"):
        delta = medians[path] - medians["library"]
        print(f"service {path} minus library: {delta / 1e6:+.3f} ms median")


def concurrency(rows):
    expected = len(CONCURRENCY_PATHS) * len(CONCURRENCY_LEVELS) * CONCURRENCY_TRIALS
    assert len(rows) == expected, len(rows)
    for name, workers in CONCURRENCY_PATHS:
        for level in CONCURRENCY_LEVELS:
            batch = [
                r
                for r in rows
                if r["path"] == name
                and int(r["concurrency"]) == level
                and (workers is None or int(r["workers"]) == workers)
            ]
            assert sorted(int(r["trial"]) for r in batch) == list(range(1, CONCURRENCY_TRIALS + 1))
            executions = {int(r["executions"]) for r in batch}
            assert len(executions) == 1, executions
            executions = executions.pop()
            elapsed = statistics.median(int(r["elapsed_ns"]) for r in batch)
            assert elapsed > 0
            label = f"{name} workers={workers if workers is not None else level}"
            print(
                f"concurrency {label} clients={level}: median batch {elapsed / 1e6:.1f} ms, "
                f"{executions / (elapsed / 1e9):.2f} executions/s"
            )


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    service(read(sys.argv[1]))
    concurrency(read(sys.argv[2]))


if __name__ == "__main__":
    main()
