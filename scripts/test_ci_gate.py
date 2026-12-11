"""Pins scripts/ci-gate.py. Run with: python3 scripts/test_ci_gate.py"""

import json
import os
import subprocess
import sys
import unittest

sys.path.insert(0, os.path.dirname(__file__))
gate = __import__("ci-gate")

JOBS = ("verify", "package", "benchmark", "dependencies")


def needs(scope, result="success", scope_result="success", **overrides):
    value = {"scope": {"result": scope_result, "outputs": {"scope": scope}}}
    for name in JOBS:
        value[name] = {"result": result, "outputs": {}}
    for name, job_result in overrides.items():
        if job_result is None:
            del value[name]
        else:
            value[name] = {"result": job_result, "outputs": {}}
    return value


class Gate(unittest.TestCase):
    def assert_gate(self, expected, value):
        passed, lines = gate.decide(value)
        self.assertEqual(passed, expected, "\n".join(lines))

    def test_full_scope_passes_only_when_every_job_succeeded(self):
        self.assert_gate(True, needs("full"))
        for name in JOBS:
            for bad in ("failure", "cancelled", "skipped"):
                self.assert_gate(False, needs("full", **{name: bad}))
            self.assert_gate(False, needs("full", **{name: None}))

    def test_docs_scope_passes_only_when_engineering_jobs_were_skipped(self):
        self.assert_gate(True, needs("docs", result="skipped"))
        for name in JOBS:
            for bad in ("failure", "cancelled", "success"):
                self.assert_gate(False, needs("docs", result="skipped", **{name: bad}))

    def test_scope_failure_or_unknown_scope_fails(self):
        for scope_result in ("failure", "cancelled", "skipped"):
            self.assert_gate(False, needs("full", scope_result=scope_result))
            self.assert_gate(False, needs("docs", result="skipped", scope_result=scope_result))
        for scope in (None, "", "partial", "FULL"):
            self.assert_gate(False, needs(scope))
        self.assertFalse(gate.decide({})[0])

    def test_command_line_fails_closed(self):
        script = os.path.join(os.path.dirname(__file__), "ci-gate.py")
        def run(env_value):
            env = {k: v for k, v in os.environ.items() if k != "NEEDS"}
            if env_value is not None:
                env["NEEDS"] = env_value
            return subprocess.run([sys.executable, "-I", script], env=env,
                                  capture_output=True, text=True).returncode
        self.assertEqual(run(json.dumps(needs("full"))), 0)
        self.assertEqual(run(json.dumps(needs("full", verify="failure"))), 1)
        self.assertEqual(run(None), 1)
        self.assertEqual(run("not json"), 1)


if __name__ == "__main__":
    unittest.main()
