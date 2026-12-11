#!/usr/bin/env python3
"""Statistics for the M5 competitor comparison (docs/records/m5/M5_C1_COMPETITORS.md §7.1).

    summarize.py SESSION_DIR [SESSION_DIR ...] > summary.txt

Each SESSION_DIR holds samples.csv with the columns
system,path,workload,round,trial,phase_ns,total_ns,status,output_bytes,output_sha256.
Trial 0 rows are setup costs. Per session and path: n, median, p95, p99 and
a 95% bootstrap interval for the median. Paired differences use the median
of each round, where the two paths ran back to back on the same runner with
the same input. A difference whose interval includes zero, or whose sign
differs between sessions, is reported as inconclusive. Standard library only.
"""
import csv
import random
import statistics
import sys
from collections import defaultdict
from pathlib import Path

RESAMPLES = 10_000
SEED = 20261211


def quantile(sorted_values, q):
    if not sorted_values:
        return float("nan")
    k = (len(sorted_values) - 1) * q
    lo = int(k)
    hi = min(lo + 1, len(sorted_values) - 1)
    return sorted_values[lo] + (sorted_values[hi] - sorted_values[lo]) * (k - lo)


def bootstrap_median(values, rng):
    n = len(values)
    medians = sorted(
        statistics.median(rng.choices(values, k=n)) for _ in range(RESAMPLES)
    )
    return quantile(medians, 0.025), quantile(medians, 0.975)


def load(session):
    samples = defaultdict(list)
    rounds = defaultdict(lambda: defaultdict(list))
    setup = defaultdict(list)
    outputs = defaultdict(set)
    for row in csv.DictReader(open(Path(session) / "samples.csv")):
        key = (row["system"], row["path"], row["workload"])
        total = int(row["total_ns"]) / 1000
        if row["trial"] == "0":
            setup[key].append(total)
            continue
        samples[key].append(total)
        rounds[key][int(row["round"])].append(total)
        outputs[row["workload"]].add((row["status"], row["output_sha256"]))
    return samples, rounds, setup, outputs


def main():
    sessions = sys.argv[1:]
    rng = random.Random(SEED)
    loaded = {s: load(s) for s in sessions}
    print(f"bootstrap: {RESAMPLES} resamples, seed {SEED}; times in microseconds\n")
    for session, (samples, _, setup, outputs) in loaded.items():
        print(f"== session {Path(session).name}")
        for workload, seen in sorted(outputs.items()):
            state = "identical" if len(seen) == 1 else f"DIFFERENT {sorted(seen)}"
            print(f"outputs {workload}: {state} across systems")
        print(f"{'system':8} {'path':18} {'workload':13} {'n':>5} {'median':>9} {'p95':>9} {'p99':>9}  95% CI median")
        for key in sorted(samples, key=lambda k: (k[2], k[0], k[1])):
            values = sorted(samples[key])
            low, high = bootstrap_median(values, rng)
            print(
                f"{key[0]:8} {key[1]:18} {key[2]:13} {len(values):5} "
                f"{statistics.median(values):9.1f} {quantile(values, 0.95):9.1f} "
                f"{quantile(values, 0.99):9.1f}  [{low:.1f}, {high:.1f}]"
            )
        for key in sorted(setup):
            values = setup[key]
            print(f"setup {key[0]} {key[1]} {key[2]}: median {statistics.median(values):.1f} over {len(values)} rounds")
        print()

    pairs = sorted({(a, b) for s in loaded.values() for a in s[0] for b in s[0]
                    if a[2] == b[2] and a < b and a[0] != b[0]})
    if pairs:
        print("== paired differences (second minus first), from per-round medians")
    for first, second in pairs:
        signs = []
        lines = []
        for session, (_, rounds, _, _) in loaded.items():
            common = sorted(set(rounds[first]) & set(rounds[second]))
            diffs = [
                statistics.median(rounds[second][r]) - statistics.median(rounds[first][r])
                for r in common
            ]
            if len(diffs) < 3:
                continue
            low, high = bootstrap_median(diffs, rng)
            median = statistics.median(diffs)
            signs.append(0 if low <= 0 <= high else (1 if median > 0 else -1))
            lines.append(
                f"  {Path(session).name}: {len(diffs)} rounds, median {median:+.1f} "
                f"[{low:+.1f}, {high:+.1f}]"
            )
        if not lines:
            continue
        verdict = (
            "inconclusive"
            if 0 in signs or len(set(signs)) > 1
            else ("second slower" if signs[0] > 0 else "second faster")
        )
        print(f"{first[2]}: {first[0]}/{first[1]} -> {second[0]}/{second[1]}: {verdict}")
        print("\n".join(lines))
    medians = defaultdict(list)
    for samples, *_ in loaded.values():
        for key, values in samples.items():
            medians[key].append(statistics.median(values))
    if len(sessions) > 1:
        print("\n== cross-session variability of the median")
        for key in sorted(medians, key=lambda k: (k[2], k[0], k[1])):
            values = medians[key]
            spread = (max(values) - min(values)) / statistics.median(values) * 100
            print(f"{key[0]:8} {key[1]:18} {key[2]:13} medians {', '.join(f'{v:.1f}' for v in values)}  spread {spread:.1f}%")


if __name__ == "__main__":
    main()
