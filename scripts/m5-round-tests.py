#!/usr/bin/env python3
"""Round-level paired tests on the preserved M5 and native benchmark samples.

  m5-round-tests.py

Reads only files already under docs/benchmarks/ and runs no benchmark. For
each M5 competitor session it pairs the two systems' per-round medians and
reports the median paired difference, how many rounds favour Isolyn, and
exact two-sided p-values of the Wilcoxon signed-rank and sign tests over the
rounds. Rounds, not individual samples, are the independent unit, because the
samples inside one round share a process, a warm-up and the runner's state.
For the matched native runs it reports Isolyn's median over direct runsc and
the exact Wilcoxon p-value over the 12 pairs. These are descriptive checks of
wording, not equivalence tests.
"""

import csv
import glob
import gzip
import itertools
import math
import os
import statistics
from collections import defaultdict

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "benchmarks")
COMPARISONS = [
    ("extism", ("isolyn", "fresh"), ("extism", "fresh")),
    ("nsjail", ("isolyn", "isolyn_http"), ("nsjail", "nsjail")),
    ("opensandbox", ("opensandbox-gvisor", "fresh"), ("isolyn", "isolyn_http")),
]


def wilcoxon_p(diffs):
    diffs = [d for d in diffs if d != 0]
    n = len(diffs)
    order = sorted(range(n), key=lambda i: abs(diffs[i]))
    ranks = [0] * n
    for position, i in enumerate(order):
        ranks[i] = position + 1
    total = n * (n + 1) / 2
    positive = sum(ranks[i] for i in range(n) if diffs[i] > 0)
    observed = min(positive, total - positive)
    extreme = 0
    for signs in itertools.product((0, 1), repeat=n):
        s = sum(rank for rank, chosen in zip(range(1, n + 1), signs) if chosen)
        if min(s, total - s) <= observed:
            extreme += 1
    return extreme / 2 ** n


def sign_p(diffs):
    n = len(diffs)
    k = min(sum(d > 0 for d in diffs), sum(d < 0 for d in diffs))
    return min(1.0, 2 * sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n)


def rounds(path):
    data = defaultdict(list)
    with gzip.open(path, "rt") as f:
        for row in csv.DictReader(f):
            if row["status"] == "ok" and row["workload"] != "-":
                key = (row["system"], row["path"], row["workload"], int(row["round"]))
                data[key].append(int(row["total_ns"]) / 1000)
    return data


def main():
    print("M5 competitor sessions: per-round medians, first minus second, microseconds")
    for name, first, second in COMPARISONS:
        for path in sorted(glob.glob(os.path.join(ROOT, f"m5-competitor-{name}-linux-amd64-*-samples.csv.gz"))):
            if "excluded" in path:
                continue
            session = os.path.basename(path).split("-")[5]
            data = rounds(path)
            for workload in sorted({key[2] for key in data}):
                diffs = []
                for r in sorted({key[3] for key in data if key[2] == workload}):
                    a = data.get((*first, workload, r))
                    b = data.get((*second, workload, r))
                    if a and b:
                        diffs.append(statistics.median(a) - statistics.median(b))
                if not diffs:
                    continue
                print(f"{name:11} {session} {workload:13} {'/'.join(first)} - {'/'.join(second)}: "
                      f"rounds {len(diffs)}, median {statistics.median(diffs):.1f}, "
                      f"range [{min(diffs):.1f}, {max(diffs):.1f}], negative {sum(d < 0 for d in diffs)}, "
                      f"Wilcoxon p {wilcoxon_p(diffs):.4f}, sign p {sign_p(diffs):.4f}")
    print()
    print("Matched native runs: Isolyn against direct runsc, 12 fresh sandboxes per path")
    for path in sorted(glob.glob(os.path.join(ROOT, "m*-native-linux-amd64-*-matched.csv"))):
        by = defaultdict(dict)
        with open(path) as f:
            for row in csv.DictReader(f):
                by[row["path"]][int(row["trial"])] = int(row["elapsed_ns"]) / 1e6
        trials = sorted(set(by["isolyn"]) & set(by["direct_runsc"]))
        diffs = [by["isolyn"][t] - by["direct_runsc"][t] for t in trials]
        isolyn = statistics.median(by["isolyn"].values())
        direct = statistics.median(by["direct_runsc"].values())
        print(f"{os.path.basename(path)}: pairs {len(diffs)}, Isolyn {isolyn:.2f} ms, runsc {direct:.2f} ms, "
              f"ratio {isolyn / direct:.3f}, Wilcoxon p {wilcoxon_p(diffs):.3f}")


if __name__ == "__main__":
    main()
