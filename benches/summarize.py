import csv
import math
import statistics
import sys
from collections import defaultdict


def percentile(values, fraction):
    return sorted(values)[math.ceil(len(values) * fraction) - 1]


def main(path):
    groups = defaultdict(list)
    with open(path, newline="") as stream:
        for row in csv.DictReader(stream):
            key = row["mode"], row["phase"], row["implementation"]
            groups[key].append((int(row["elapsed_ns"]), int(row["executions"])))

    print("Mode/phase              Percentile   Isolyn µs  Wasmtime µs     Δ µs      Δ %")
    for mode, phase in [
        ("warm", "execution"),
        ("cold", "execution"),
        ("cold", "first_run"),
        ("cold", "setup"),
        ("cold", "registration"),
        ("cold", "compilation"),
        ("cold", "registration_other"),
    ]:
        values = [
            [elapsed / 1000 for elapsed, _ in groups[mode, phase, implementation]]
            for implementation in ("isolyn", "wasmtime")
        ]
        for p in (0.5, 0.95, 0.99):
            left, right = (percentile(samples, p) for samples in values)
            delta = left - right
            print(
                f"{mode + '/' + phase:<24} p{p * 100:02.0f}"
                f"   {left:10.2f}  {right:11.2f}  {delta:+8.2f}  {delta / right:+8.1%}"
            )

    for implementation in ("isolyn", "wasmtime"):
        rates = [
            count * 1e9 / elapsed
            for elapsed, count in groups["concurrent", "batch", implementation]
        ]
        print(f"{implementation} median concurrent throughput: {statistics.median(rates):,.1f} runs/s")


if __name__ == "__main__":
    main(sys.argv[1])
