#!/usr/bin/env python3
"""Tests for the dataset inventory and Wilcoxon checks in m5-round-tests.py.

Each test works on a temporary copy of the listed evidence, so the committed
files are never touched. The first omission test reproduces the defect
corrected on 2026-12-15: a dataset outside the inventory must fail the check,
not drop out of the analysis.
"""

import importlib.util
import os
import shutil
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("round_tests", os.path.join(HERE, "m5-round-tests.py"))
rt = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rt)


def files_needed():
    names = [name for _, name, _ in rt.MATCHED_RUNS]
    names += [rt.competitor_file(n, r) for n, r, _ in rt.COMPETITOR_SESSIONS]
    return names + [rt.NATIVE_INVENTORY, rt.WORKFLOW_RUNS]


class Evidence(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        for name in files_needed():
            shutil.copyfile(os.path.join(rt.ROOT, name), os.path.join(self.root, name))

    def tearDown(self):
        shutil.rmtree(self.root)

    def errors(self, matched_runs=rt.MATCHED_RUNS):
        return rt.check_inventory(self.root, matched_runs)[1]

    def assertError(self, fragment, errors):
        self.assertTrue(any(fragment in e for e in errors), f"{fragment!r} not in {errors}")

    def test_committed_evidence_passes(self):
        runs, errors = rt.check_inventory()
        self.assertEqual(errors, [])
        self.assertEqual(len(runs), 17)

    def test_copy_passes(self):
        self.assertEqual(self.errors(), [])

    def test_unlisted_unsuffixed_dataset_fails(self):
        # The original defect: a filename pattern skipped this file silently.
        without = tuple(r for r in rt.MATCHED_RUNS if r[1] != "m2-native-linux-amd64.csv")
        errors = self.errors(without)
        self.assertError("m2-native-linux-amd64.csv: matched runsc dataset not in the inventory", errors)
        self.assertError("historical dataset m2-native-linux-amd64.csv is not listed", errors)

    def test_new_unlisted_dataset_fails_whatever_its_name(self):
        shutil.copyfile(os.path.join(self.root, "m3-native-linux-amd64.csv"),
                        os.path.join(self.root, "anything.csv"))
        self.assertError("anything.csv: matched runsc dataset not in the inventory", self.errors())

    def test_other_samples_with_the_same_header_are_not_matched_datasets(self):
        path = os.path.join(self.root, "service.csv")
        with open(path, "w") as f:
            f.write("path,trial,elapsed_ns\nlibrary,1,5\n")
        self.assertEqual(self.errors(), [])

    def test_missing_dataset_fails(self):
        os.remove(os.path.join(self.root, "m3-native-linux-amd64.csv"))
        self.assertError("m3-native-linux-amd64.csv: listed for run 48663732481 but missing", self.errors())

    def test_changed_dataset_fails(self):
        path = os.path.join(self.root, "m6-native-linux-amd64-48844182966-matched.csv")
        with open(path, "a") as f:
            f.write("\n")
        self.assertError("does not match the inventory", self.errors())

    def test_duplicate_run_fails(self):
        run, name, digest = rt.MATCHED_RUNS[0]
        duplicated = rt.MATCHED_RUNS + ((run, name + ".copy", digest + "0"),)
        self.assertError("duplicate run ID 48644320868", self.errors(duplicated))

    def test_inventory_file_disagreement_fails(self):
        path = os.path.join(self.root, rt.WORKFLOW_RUNS)
        text = open(path).read().replace(",passed,included,", ",not reached,excluded,", 1)
        open(path, "w").write(text)
        self.assertError("disagree with the inventory", self.errors())

    def test_unlisted_competitor_session_fails(self):
        shutil.copyfile(os.path.join(self.root, rt.competitor_file("nsjail", "48769633938")),
                        os.path.join(self.root, rt.competitor_file("nsjail", "1")))
        self.assertError("competitor samples not in the inventory", self.errors())


class Dataset(unittest.TestCase):
    def load(self, text):
        with tempfile.NamedTemporaryFile("w", suffix=".csv", delete=False) as f:
            f.write(text)
        try:
            return rt.load_matched(f.name)
        finally:
            os.remove(f.name)

    def rows(self, skip=None, extra=""):
        lines = ["path,trial,elapsed_ns"]
        for t in range(1, 13):
            for p in ("isolyn", "direct_runsc"):
                if (p, t) != skip:
                    lines.append(f"{p},{t},{1000 + t}")
        return "\n".join(lines) + "\n" + extra

    def test_complete_dataset_loads(self):
        self.assertEqual(len(self.load(self.rows())["isolyn"]), 12)

    def test_missing_pair_fails(self):
        with self.assertRaisesRegex(rt.InventoryError, "trials incomplete"):
            self.load(self.rows(skip=("direct_runsc", 7)))

    def test_duplicate_trial_fails(self):
        with self.assertRaisesRegex(rt.InventoryError, "duplicate isolyn trial 3"):
            self.load(self.rows(extra="isolyn,3,1003\n"))

    def test_extra_trial_fails(self):
        with self.assertRaisesRegex(rt.InventoryError, "trials incomplete"):
            self.load(self.rows(extra="isolyn,13,1013\ndirect_runsc,13,1013\n"))

    def test_invalid_values_fail(self):
        for bad, message in (("isolyn,x,1", "integers"), ("isolyn,13,0", "positive"),
                             ("runc,1,5", "unknown path"), ("isolyn,1", "3 fields")):
            with self.assertRaisesRegex(rt.InventoryError, message):
                self.load(self.rows(extra=bad + "\n"))

    def test_wrong_header_fails(self):
        with self.assertRaisesRegex(rt.InventoryError, "header"):
            self.load(self.rows().replace("elapsed_ns", "ns", 1))


class Wilcoxon(unittest.TestCase):
    def test_known_values(self):
        self.assertEqual(rt.wilcoxon_p([1, -2, 3]), 0.75)
        self.assertEqual(rt.wilcoxon_p(list(range(1, 13))), 2 / 4096)

    def test_unsupported_inputs_are_rejected(self):
        for diffs, message in (([], "supported range"), (list(range(1, 22)), "supported range"),
                               ([1, 0, 2], "zero difference"), ([1, -1, 2], "tied")):
            with self.assertRaisesRegex(ValueError, message):
                rt.wilcoxon_p(diffs)


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]] + sys.argv[1:], verbosity=1)
