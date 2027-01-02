# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The tables of guizo/against-blood say what the results say, and a fault that Guizo lets through is an error."""

import copy
import importlib.util
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FOLDER = ROOT / "guizo/against-blood"
spec = importlib.util.spec_from_file_location("against_blood_results", FOLDER / "results.py")
results = importlib.util.module_from_spec(spec)
spec.loader.exec_module(results)

REFUSED = {"prove": {"exit": 1}, "runs": []}
RUNS = {"prove": {"exit": 0}, "runs": [{"exit": 0}]}


class AgainstBlood(unittest.TestCase):
    def test_what_became_of_a_program(self):
        def ended(steps, *runs):
            return results.ended({"build": {"exit": steps}, "runs": [{"exit": it} for it in runs]})

        self.assertEqual(ended(1), "refused")
        self.assertEqual(ended(0, 101), "stopped")
        self.assertEqual(ended(0, 0, "SIGILL"), "sometimes")
        self.assertEqual(ended(0, 0, 0), "ran")

    def test_a_small_difference_is_none_and_a_loss_is_said(self):
        self.assertEqual(results.beside(1.0, 1.09), "about the same")
        self.assertEqual(results.beside(1.0, 2.0), "2.0 times as slow")
        self.assertEqual(results.beside(3.0, 2.0), "**1.5 times as fast**")

    def test_a_fault_that_all_refuse_puts_nobody_ahead(self):
        name = "05_index_past_the_end"
        for others, shown in ((REFUSED, "Refused before it runs"), (RUNS, "**Refused before it runs**")):
            bad = {"rust": others, "blood": RUNS, "guizo": REFUSED}
            self.assertTrue(results.safety({"safety": {name: {"bad": bad}}}).endswith(f"| {shown} |"))

    def test_a_fault_that_guizo_proves_is_an_error(self):
        name = "05_index_past_the_end"
        right = {"safety": {name: {"bad": {"guizo": REFUSED}, "good": {"guizo": RUNS}}}}
        self.assertEqual(results.faults(right), [])
        proved = copy.deepcopy(right)
        proved["safety"][name]["bad"]["guizo"] = RUNS
        self.assertEqual(results.faults(proved), [f"{name}: Guizo proved the faulty program"])
        lost = copy.deepcopy(right)
        lost["safety"][name]["good"]["guizo"] = REFUSED
        self.assertEqual(results.faults(lost), [f"{name}: Guizo did not prove and run the correct program"])

    def test_each_fault_and_program_has_its_files_and_its_name(self):
        self.assertEqual(sorted(results.SAFETY), sorted(it.name for it in (FOLDER / "safety").iterdir() if it.is_dir()))
        sources = {it.stem for it in (FOLDER / "speed/rs").glob("*.rs")}
        self.assertEqual(sources | {"words_secure"}, set(results.SPEED))

    def test_the_page_has_the_tables_of_its_run(self):
        page = (FOLDER / "README.md").read_text(encoding="utf-8")
        seen = re.search(r"Seen in \[run (\d+)\]\((\S+)\)", page)
        if seen is None:
            self.assertIn("has not been recorded yet", page)
            return
        record = json.loads((ROOT / f"guizo/measurements/against-blood-run-{seen[1]}.json").read_text(encoding="utf-8"))
        self.assertEqual(results.on_page(page, record, seen[2]), page)


if __name__ == "__main__":
    unittest.main()
