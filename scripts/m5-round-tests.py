#!/usr/bin/env python3
"""Round-level paired tests on the preserved M5 and native benchmark samples.

  m5-round-tests.py           print the analysis
  m5-round-tests.py --check   validate the dataset inventory only

Reads only files already under docs/benchmarks/ and runs no benchmark. For
each M5 competitor session it pairs the two systems' per-round medians and
reports the median paired difference, how many rounds favour Isolyn, and
exact two-sided p-values of the Wilcoxon signed-rank and sign tests over the
rounds. Rounds, not individual samples, are the independent unit, because the
samples inside one round share a process, a warm-up and the runner's state.
For each matched native run it reports Isolyn's median over direct runsc and
the exact Wilcoxon p-value over that run's 12 pairs. Runs are reported one by
one and never pooled: their runners, runsc releases and revisions differ.
These are descriptive checks of wording, not equivalence tests, and the
per-run p-values are not adjusted for multiple comparisons.

Datasets are named explicitly below, with their SHA-256 digests, instead of
being found by filename pattern. A pattern missed two matched runs whose files
predate the run-ID naming rule (corrected 2026-12-15). The check fails if a
listed file is missing, changed or malformed, if the inventory files disagree
with this list, or if docs/benchmarks/ holds a matched dataset that is not
listed.
"""

import argparse
import csv
import gzip
import hashlib
import io
import itertools
import math
import os
import statistics
import sys
from collections import defaultdict

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "docs", "benchmarks")
NATIVE_INVENTORY = "m7-native-matched-runsc-inventory.csv"
WORKFLOW_RUNS = "m7-native-workflow-runs.csv"

# Every completed run of gvisor::launcher::tests::matched_runsc_benchmark in
# the native workflow (.github/workflows/gvisor-native.yml): run ID, dataset,
# SHA-256. The two unsuffixed M2 and M3 files predate the run-ID naming rule.
MATCHED_RUNS = (
    ("48644320868", "m2-native-linux-amd64.csv", "c4846d39ba21ddcc36482d81618121698d2f15c236bf3ca72ae00e85c14d1223"),
    ("48650505408", "m2-native-linux-amd64-48650505408-matched.csv", "a0580ecbaf529d667ffd07571c488aabccae3936eecddbbd40d6953335419961"),
    ("48663732481", "m3-native-linux-amd64.csv", "8bd7ce87a2241a15458ee80049036cfd5869a985b1d56d90954bbfbdcc0e71d3"),
    ("48666677742", "m3-native-linux-amd64-48666677742-matched.csv", "6f269abae449caa1e213ba284514b87bf1e299923d297a515d35f992f4f77ac6"),
    ("48670765603", "m3-native-linux-amd64-48670765603-matched.csv", "f91bc2d37298576c70fb223a6d29280f3baab84ed1d01b67e20ba6bc6b89f2ad"),
    ("48681678003", "m4-native-linux-amd64-48681678003-matched.csv", "0f78d244d96260bbdad851ea834b1af5d2d1d5499c150f054381ae5d5e8a8a08"),
    ("48683779409", "m4-native-linux-amd64-48683779409-matched.csv", "f1ee721e4a4b2c82338fa19f6bf87490dcdeb5e35c75ff4ace0cf05f7062dc40"),
    ("48689796628", "m5-native-linux-amd64-48689796628-matched.csv", "56def7cb483eb798a57b47c11873039b803a2524a56136f2226aec50bf8b222b"),
    ("48691149076", "m5-native-linux-amd64-48691149076-matched.csv", "f1b1dc35a57399fb399c62334609a23e17b61d838abd52ee569bd1499aeb8b39"),
    ("48697141863", "m5-native-linux-amd64-48697141863-matched.csv", "3643d3423f015f81910ec66bb232fed264d455408fec576b3bf6c6a61ccf842f"),
    ("48700306392", "m5-native-linux-amd64-48700306392-matched.csv", "e1396fddd770182a20da28055908e8aa9845388b101e958cd00574aac633eff5"),
    ("48705306765", "m5-native-linux-amd64-48705306765-matched.csv", "72e191bf2e47109859fbacb848c602bed7ffa879d47e4adbef7d55843da407d9"),
    ("48779087576", "m5-native-linux-amd64-48779087576-matched.csv", "f11ae9246e29fe7db152df7204c08ebb8117e7a0f9e11bedb0db844de220af02"),
    ("48782848465", "m5-native-linux-amd64-48782848465-matched.csv", "ea82384ec2c99b0618b4c0bd99c8308b2088604106f20b292cdaf274c362af2f"),
    ("48813315707", "m6-native-linux-amd64-48813315707-matched.csv", "2ca154d6f197fbb8716dd85ad39d7be958d786837b833145aa7fc8437c7dca81"),
    ("48819530941", "m6-native-linux-amd64-48819530941-matched.csv", "e506a5c866d3b5dcfdca4c40e1ad3e629a50e78db4498d1823a9a1da8c64a6e9"),
    ("48844182966", "m6-native-linux-amd64-48844182966-matched.csv", "e8254d7876b59be6f95d9ac9ef4dbf94b408db0c6fb976ee96dfea8ac9b91d98"),
)
UNSUFFIXED = {"m2-native-linux-amd64.csv", "m3-native-linux-amd64.csv"}
WORKFLOW_RUN_COUNT = 48
PAIRS = 12
MATCHED_HEADER = ["path", "trial", "elapsed_ns"]
MATCHED_PATHS = {"isolyn", "direct_runsc"}

# Accepted M5 competitor sessions: comparison, run ID, samples file, SHA-256.
# The excluded OpenSandbox session 48770097451 kept no samples file.
COMPARISONS = {
    "extism": (("isolyn", "fresh"), ("extism", "fresh")),
    "nsjail": (("isolyn", "isolyn_http"), ("nsjail", "nsjail")),
    "opensandbox": (("opensandbox-gvisor", "fresh"), ("isolyn", "isolyn_http")),
}
COMPETITOR_SESSIONS = (
    ("extism", "48702969441", "1ac2cb6fc2148aaae9aff6176a542d9117f935936cd2be8ca9c36639c963b883"),
    ("extism", "48705311105", "dec828d3580438a962df0c76645de09d2c0b2c51811e278c4163ddd2d8544f36"),
    ("extism", "48705315732", "9d1a35dc2be36175915de6abdcd040cb3c7548df76fe1f40dce787e3c550b578"),
    ("nsjail", "48769633938", "8b61f217aa0734e57936eb8ccf34b01a678f7592448b4afffb58a678c1de61ad"),
    ("nsjail", "48771418644", "3b4675ed4e1c63d7251036ea23a0c9ab3f16eb329fffa5a7b952a4e05d58cf9f"),
    ("nsjail", "48771424485", "987422bba6cc52e105adb4992d044a16581ffc113ba0e54c435bd970333c3e6f"),
    ("opensandbox", "48773902790", "68d34729a8971ec89b106c1b4a84ae70243cef53fa6199e8d3281ad4e8ab7529"),
    ("opensandbox", "48773908355", "82b77036eb7b8dd1a18632d858a8c47d44b6015faf8adafb14abe1a824477a0d"),
    ("opensandbox", "48773914419", "edc8ed4869872fe2d06b645650bd195b8af2425d197ddb292c441a030b17995b"),
)
# The exact enumeration below is 2**n; larger samples need another method.
MAX_WILCOXON_N = 20


class InventoryError(Exception):
    pass


def competitor_file(name, run):
    return f"m5-competitor-{name}-linux-amd64-{run}-samples.csv.gz"


def wilcoxon_p(diffs):
    """Exact two-sided Wilcoxon signed-rank p-value over the smaller rank sum.

    Ranks are 1..n, so the test is exact only without zero differences and
    without tied absolute differences. Those inputs, and sizes outside
    1..MAX_WILCOXON_N, are rejected rather than handled approximately.
    """
    n = len(diffs)
    if not 1 <= n <= MAX_WILCOXON_N:
        raise ValueError(f"Wilcoxon: {n} differences; supported range is 1 to {MAX_WILCOXON_N}")
    if any(d == 0 for d in diffs):
        raise ValueError("Wilcoxon: zero difference; this exact implementation does not handle zeros")
    if len({abs(d) for d in diffs}) != n:
        raise ValueError("Wilcoxon: tied absolute differences; this exact implementation does not handle ties")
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


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def read_text(path):
    with open(path, "rb") as f:
        raw = f.read()
    if path.endswith(".gz"):
        raw = gzip.decompress(raw)
    return raw.decode("utf-8")


def is_matched_dataset(path):
    """Recognise a matched runsc dataset by content, not by name."""
    try:
        rows = list(csv.reader(io.StringIO(read_text(path))))
    except (OSError, UnicodeDecodeError, EOFError, gzip.BadGzipFile):
        return False
    return bool(rows) and rows[0] == MATCHED_HEADER and "direct_runsc" in {r[0] for r in rows[1:] if r}


def load_matched(path):
    """Read one matched dataset; every trial 1..12 once per path, positive integer ns."""
    name = os.path.basename(path)
    rows = list(csv.reader(io.StringIO(read_text(path))))
    if not rows or rows[0] != MATCHED_HEADER:
        raise InventoryError(f"{name}: header is not {','.join(MATCHED_HEADER)}")
    by = defaultdict(dict)
    for line, row in enumerate(rows[1:], start=2):
        if len(row) != 3:
            raise InventoryError(f"{name}:{line}: expected 3 fields, found {len(row)}")
        label, trial, elapsed = row
        if label not in MATCHED_PATHS:
            raise InventoryError(f"{name}:{line}: unknown path {label!r}")
        if not (trial.isdigit() and elapsed.isdigit()):
            raise InventoryError(f"{name}:{line}: trial and elapsed_ns must be non-negative integers")
        trial, elapsed = int(trial), int(elapsed)
        if elapsed <= 0:
            raise InventoryError(f"{name}:{line}: elapsed_ns must be positive")
        if trial in by[label]:
            raise InventoryError(f"{name}:{line}: duplicate {label} trial {trial}")
        by[label][trial] = elapsed / 1e6
    expected = set(range(1, PAIRS + 1))
    for label in sorted(MATCHED_PATHS):
        if set(by[label]) != expected:
            missing = sorted(expected - set(by[label]))
            extra = sorted(set(by[label]) - expected)
            raise InventoryError(f"{name}: {label} trials incomplete (missing {missing}, unexpected {extra})")
    return by


def read_csv_rows(path):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def check_inventory(root=ROOT, matched_runs=MATCHED_RUNS, sessions=COMPETITOR_SESSIONS):
    """Validate every listed dataset and the inventory files; return (runs, errors)."""
    errors = []
    runs = {}

    ids = [r for r, _, _ in matched_runs]
    names = [n for _, n, _ in matched_runs]
    digests = [d for _, _, d in matched_runs]
    for label, values in (("run ID", ids), ("dataset", names), ("SHA-256", digests)):
        duplicates = sorted({v for v in values if values.count(v) > 1})
        if duplicates:
            errors.append(f"matched inventory: duplicate {label} {', '.join(duplicates)}")
    for name in sorted(UNSUFFIXED - set(names)):
        errors.append(f"matched inventory: historical dataset {name} is not listed")

    for run, name, digest in matched_runs:
        path = os.path.join(root, name)
        if not os.path.isfile(path):
            errors.append(f"{name}: listed for run {run} but missing")
            continue
        actual = sha256(path)
        if actual != digest:
            errors.append(f"{name}: SHA-256 {actual} does not match the inventory {digest}")
            continue
        try:
            runs[run] = (name, load_matched(path))
        except InventoryError as e:
            errors.append(str(e))

    provenance_path = os.path.join(root, NATIVE_INVENTORY)
    if not os.path.isfile(provenance_path):
        errors.append(f"{NATIVE_INVENTORY}: missing")
        provenance = []
    else:
        provenance = read_csv_rows(provenance_path)
        listed = {(r["run_id"], r["dataset"], r["sha256"]) for r in provenance}
        if len(provenance) != len(listed):
            errors.append(f"{NATIVE_INVENTORY}: duplicate rows")
        if listed != set(matched_runs):
            errors.append(f"{NATIVE_INVENTORY}: rows differ from the script's inventory: "
                          f"{sorted(listed ^ set(matched_runs))}")
        for r in provenance:
            if r["matched_test"] != "passed":
                errors.append(f"{NATIVE_INVENTORY}: run {r['run_id']} is listed but its matched test did not pass")
        if len({r["harness_sha256"] for r in provenance}) > 1:
            errors.append(f"{NATIVE_INVENTORY}: runs list different harness digests")

    workflow_path = os.path.join(root, WORKFLOW_RUNS)
    if not os.path.isfile(workflow_path):
        errors.append(f"{WORKFLOW_RUNS}: missing")
    else:
        workflow = read_csv_rows(workflow_path)
        run_ids = [r["run_id"] for r in workflow]
        if len(run_ids) != len(set(run_ids)):
            errors.append(f"{WORKFLOW_RUNS}: duplicate run IDs")
        if len(set(run_ids)) != WORKFLOW_RUN_COUNT:
            errors.append(f"{WORKFLOW_RUNS}: {len(set(run_ids))} runs, expected {WORKFLOW_RUN_COUNT}")
        passed = {r["run_id"] for r in workflow if r["matched_test"] == "passed"}
        included = {r["run_id"] for r in workflow if r["matched_dataset"] == "included"}
        if passed != set(ids):
            errors.append(f"{WORKFLOW_RUNS}: completed matched runs {sorted(passed ^ set(ids))} "
                          "disagree with the inventory")
        if included != passed:
            errors.append(f"{WORKFLOW_RUNS}: a completed matched run is not included, "
                          f"or an incomplete one is: {sorted(included ^ passed)}")

    listed_sessions = set()
    for name, run, digest in sessions:
        file = competitor_file(name, run)
        listed_sessions.add(file)
        path = os.path.join(root, file)
        if not os.path.isfile(path):
            errors.append(f"{file}: listed competitor session but missing")
        elif sha256(path) != digest:
            errors.append(f"{file}: SHA-256 does not match the inventory")

    for entry in sorted(os.listdir(root)):
        path = os.path.join(root, entry)
        if not os.path.isfile(path):
            continue
        if entry.endswith((".csv", ".csv.gz")) and entry not in names and is_matched_dataset(path):
            errors.append(f"{entry}: matched runsc dataset not in the inventory")
        if entry.startswith("m5-competitor-") and entry.endswith("-samples.csv.gz") and entry not in listed_sessions:
            errors.append(f"{entry}: competitor samples not in the inventory")

    if len(runs) != len(matched_runs) and not errors:
        errors.append("matched inventory: not every dataset was read")
    return runs, errors


def rounds(path):
    data = defaultdict(list)
    for row in csv.DictReader(io.StringIO(read_text(path))):
        if row["status"] == "ok" and row["workload"] != "-":
            key = (row["system"], row["path"], row["workload"], int(row["round"]))
            data[key].append(int(row["total_ns"]) / 1000)
    return data


def competitor_report(root, sessions):
    print("M5 competitor sessions: per-round medians, first minus second, microseconds")
    for name, run, _ in sessions:
        first, second = COMPARISONS[name]
        data = rounds(os.path.join(root, competitor_file(name, run)))
        for workload in sorted({key[2] for key in data}):
            diffs = []
            for r in sorted({key[3] for key in data if key[2] == workload}):
                a = data.get((*first, workload, r))
                b = data.get((*second, workload, r))
                if a and b:
                    diffs.append(statistics.median(a) - statistics.median(b))
            if not diffs:
                continue
            print(f"{name:11} {run} {workload:13} {'/'.join(first)} - {'/'.join(second)}: "
                  f"rounds {len(diffs)}, median {statistics.median(diffs):.1f}, "
                  f"range [{min(diffs):.1f}, {max(diffs):.1f}], negative {sum(d < 0 for d in diffs)}, "
                  f"Wilcoxon p {wilcoxon_p(diffs):.4f}, sign p {sign_p(diffs):.4f}")


def native_results(runs, matched_runs=MATCHED_RUNS):
    results = []
    for run, name, _ in matched_runs:
        by = runs[run][1]
        diffs = [by["isolyn"][t] - by["direct_runsc"][t] for t in range(1, PAIRS + 1)]
        isolyn = statistics.median(by["isolyn"].values())
        direct = statistics.median(by["direct_runsc"].values())
        results.append({
            "run": run, "dataset": name, "pairs": len(diffs),
            "isolyn": isolyn, "direct": direct,
            "percent": 100 * (isolyn / direct - 1), "p": wilcoxon_p(diffs),
        })
    return results


def native_report(root, runs):
    provenance = {r["run_id"]: r for r in read_csv_rows(os.path.join(root, NATIVE_INVENTORY))}
    results = native_results(runs)
    print("Matched native runs: Isolyn against direct runsc, 12 fresh sandboxes per path, one run per line")
    for r in results:
        p = provenance[r["run"]]
        print(f"{r['run']} {p['milestone']} {p['revision'][:7]} {p['cpu_model']}, {p['vcpus']} vCPU, "
              f"runsc {p['runsc']}: pairs {r['pairs']}, Isolyn {r['isolyn']:.3f} ms, "
              f"runsc {r['direct']:.3f} ms, {r['percent']:+.2f}%, Wilcoxon p {r['p']:.3f}")
    below = [r for r in results if r["p"] < 0.05]
    print(f"Runs {len(results)}, pairs {sum(r['pairs'] for r in results)}; Isolyn's median from "
          f"{min(r['percent'] for r in results):+.2f}% to {max(r['percent'] for r in results):+.2f}% "
          f"of direct runsc; unadjusted p < 0.05 in {len(below)} "
          f"({', '.join(r['run'] for r in below) or 'none'}). Not pooled; equivalence not tested.")


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="validate the dataset inventory and exit")
    parser.add_argument("--root", default=ROOT, help=argparse.SUPPRESS)
    args = parser.parse_args(argv)
    runs, errors = check_inventory(args.root)
    if errors:
        for e in errors:
            print(f"m5-round-tests: {e}", file=sys.stderr)
        return 1
    if args.check:
        print(f"m5-round-tests: {len(runs)} matched runsc datasets and "
              f"{len(COMPETITOR_SESSIONS)} competitor sessions verified")
        return 0
    competitor_report(args.root, COMPETITOR_SESSIONS)
    print()
    native_report(args.root, runs)
    return 0


if __name__ == "__main__":
    sys.exit(main())
