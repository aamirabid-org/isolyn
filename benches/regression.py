"""Benchmark regression gate (decision D8).

Usage:
  regression.py baseline RUN_ID=DIR ...      print a baseline as JSON
  regression.py check BASELINE DIR [DIR ...]  compare runs with the baseline

Each DIR holds one CI benchmark run: environment.txt, matched.csv (benches/
echo.rs) and service.csv (benches/service.rs). Absolute times vary between
hosted runners, so every metric is a ratio measured within one run:

  warm_execution   median Isolyn / median direct Wasmtime, warm executions
  cold_first_run   median Isolyn / median direct Wasmtime, first runs
  http_persistent  median per-trial HTTP (persistent connection) / library
  http_fresh       median per-trial HTTP (fresh connection) / library

A regression is the relative increase of a ratio over the baseline for the
same CPU model. With several DIRs (repeat measurements of the same commit)
the smallest increase counts, so a regression must appear in every repeat.

Bands: below 10% recorded; 10-25% investigate; 25-50% CI warning; 50-100%
mandatory engineering review; 100% or more fails. Baselines with fewer than
MIN_BASELINE_RUNS runs are recorded but never gate.

Exit status: 0 pass, 1 failure, 3 a single run reached the warning band and
must be repeated before it counts.
"""

import csv
import json
import statistics
import sys

METRICS = ("warm_execution", "cold_first_run", "http_persistent", "http_fresh")
MIN_BASELINE_RUNS = 3
BANDS = (
    (1.00, "fail", "failure: regression of 100% or more"),
    (0.50, "review", "mandatory engineering review"),
    (0.25, "warning", "CI warning"),
    (0.10, "investigate", "investigate"),
    (float("-inf"), "record", "recorded"),
)


def cpu_model(directory):
    with open(f"{directory}/environment.txt") as data:
        for line in data:
            if line.startswith("Model name:"):
                return line.split(":", 1)[1].strip()
    raise SystemExit(f"{directory}: no CPU model in environment.txt")


def ratios(directory):
    matched = {}
    with open(f"{directory}/matched.csv", newline="") as data:
        for row in csv.DictReader(data):
            key = row["mode"], row["phase"], row["implementation"]
            matched.setdefault(key, []).append(int(row["elapsed_ns"]))

    def paired_runtime(mode, phase):
        isolyn = statistics.median(matched[mode, phase, "isolyn"])
        wasmtime = statistics.median(matched[mode, phase, "wasmtime"])
        assert isolyn > 0 and wasmtime > 0, (mode, phase)
        return isolyn / wasmtime

    latency = {}
    with open(f"{directory}/service.csv", newline="") as data:
        for row in csv.DictReader(data):
            if row["mode"] == "latency":
                latency.setdefault(row["path"], {})[int(row["trial"])] = int(row["elapsed_ns"])
    library = latency["library"]

    def paired_service(path):
        samples = latency[path]
        assert set(samples) == set(library) and library, path
        return statistics.median(samples[trial] / library[trial] for trial in library)

    return {
        "warm_execution": paired_runtime("warm", "execution"),
        "cold_first_run": paired_runtime("cold", "first_run"),
        "http_persistent": paired_service("http_persistent"),
        "http_fresh": paired_service("http_fresh"),
    }


def band(increase):
    for floor, name, text in BANDS:
        if increase >= floor:
            return name, text
    raise AssertionError(increase)


def baseline(arguments):
    runners = {}
    for argument in arguments:
        run, directory = argument.split("=", 1)
        entry = runners.setdefault(cpu_model(directory), {"runs": [], "samples": []})
        entry["runs"].append(int(run))
        entry["samples"].append(ratios(directory))
    output = {}
    for model, entry in sorted(runners.items()):
        output[model] = {
            "runs": entry["runs"],
            "metrics": {
                metric: round(statistics.median(s[metric] for s in entry["samples"]), 4)
                for metric in METRICS
            },
        }
    json.dump({"min_runs": MIN_BASELINE_RUNS, "runners": output}, sys.stdout, indent=2)
    print()


def check(baseline_path, directories):
    with open(baseline_path) as data:
        runners = json.load(data)["runners"]
    models = {cpu_model(directory) for directory in directories}
    if len(models) != 1:
        raise SystemExit(f"repeat measurements ran on different CPUs: {sorted(models)}")
    model = models.pop()
    measured = [ratios(directory) for directory in directories]
    reference = runners.get(model)
    gating = reference is not None and len(reference["runs"]) >= MIN_BASELINE_RUNS
    print(f"CPU: {model}; runs compared: {len(measured)}")
    if reference is None:
        print("No baseline for this CPU model: ratios are recorded only.")
    elif not gating:
        print(f"Baseline has {len(reference['runs'])} run(s), fewer than "
              f"{MIN_BASELINE_RUNS}: ratios are recorded only.")

    print(f"{'Metric':<16} {'baseline':>9} {'measured':>18}  {'change':>8}  band")
    annotations = []
    worst = "record"
    order = [name for _, name, _ in reversed(BANDS)]
    for metric in METRICS:
        values = [run[metric] for run in measured]
        shown = ", ".join(f"{value:.3f}" for value in values)
        if reference is None:
            print(f"{metric:<16} {'-':>9} {shown:>18}  {'-':>8}  recorded")
            continue
        base = reference["metrics"][metric]
        increase = min(values) / base - 1
        name, text = band(increase)
        if not gating:
            name, text = "record", "recorded (provisional baseline)"
        print(f"{metric:<16} {base:9.3f} {shown:>18}  {increase:+8.1%}  {text}")
        message = f"{metric} ratio {min(values):.3f} is {increase:+.1%} against baseline {base:.3f} on {model}"
        if name == "investigate":
            annotations.append(f"::notice::{message}: investigate")
        elif name in ("warning", "review", "fail"):
            level = "error" if name == "fail" else "warning"
            annotations.append(f"::{level}::{message}: {text}")
        if order.index(name) > order.index(worst):
            worst = name

    if worst in ("warning", "review", "fail") and len(measured) < 2:
        print("Unconfirmed: repeat the measurement before this result counts.")
        return 3
    for annotation in annotations:
        print(annotation)
    if worst == "fail":
        return 1
    return 0


def main():
    if len(sys.argv) >= 3 and sys.argv[1] == "baseline":
        baseline(sys.argv[2:])
        return 0
    if len(sys.argv) >= 4 and sys.argv[1] == "check":
        return check(sys.argv[2], sys.argv[3:])
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main())
