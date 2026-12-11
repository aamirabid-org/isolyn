"""Decides the "Required checks" result from the results of the other CI jobs.

Reads the workflow's `needs` context as JSON from the NEEDS environment
variable. Passes only if:
- the scope job succeeded and chose "docs" or "full";
- for "full", every engineering job succeeded;
- for "docs", every engineering job was skipped.

Any other combination fails, including a failed, cancelled or missing job,
an engineering job that ran on a documentation-only change, or an unknown
scope. scripts/test_ci_gate.py pins the behaviour.
"""

import json
import os
import sys

ENGINEERING = ("verify", "package", "benchmark", "dependencies")


def decide(needs):
    """Returns (passed, lines) for a `needs` mapping."""
    lines = []
    scope_job = needs.get("scope")
    if scope_job is None:
        return False, ["scope: missing"]
    scope = scope_job.get("outputs", {}).get("scope")
    lines.append(f"scope: {scope_job.get('result')} ({scope})")
    if scope_job.get("result") != "success" or scope not in ("docs", "full"):
        return False, lines + ["the change scope did not complete with a known scope"]

    expected = "success" if scope == "full" else "skipped"
    passed = True
    for name in ENGINEERING:
        job = needs.get(name)
        result = job.get("result") if job else "missing"
        ok = result == expected
        passed = passed and ok
        lines.append(f"{name}: {result} (expected {expected})")
    if not passed:
        lines.append("a required job did not end as the change scope requires")
    return passed, lines


def main():
    raw = os.environ.get("NEEDS")
    if not raw:
        print("NEEDS is not set")
        return 1
    try:
        needs = json.loads(raw)
    except json.JSONDecodeError as error:
        print(f"NEEDS is not valid JSON: {error}")
        return 1
    passed, lines = decide(needs)
    for line in lines:
        print(line)
    print("Required checks: " + ("passed" if passed else "FAILED"))
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
