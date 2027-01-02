# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import importlib.util
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("windows_run", ROOT / "guizo" / "ci" / "windows_run.py")
windows_run = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(windows_run)


class Parts(unittest.TestCase):
    def test_the_carriage_returns_go(self):
        self.assertEqual(windows_run.parts("== a\r\none \r\nexit=0\r\n== b\r\nexit=3\r\n"), {"a": "one\nexit=0", "b": "exit=3"})

    def test_a_part_that_is_there_twice(self):
        with self.assertRaisesRegex(ValueError, "twice"):
            windows_run.parts("== a\n== a\n")

    def test_a_line_that_belongs_to_no_part(self):
        with self.assertRaisesRegex(ValueError, "before the first part"):
            windows_run.parts("Access is denied.\n== a\n")

    def test_every_expected_text_can_be_read(self):
        for name, place in windows_run.SMALL.items():
            text = (windows_run.TESTS / place / "expected.txt").read_text(encoding="utf-8")
            self.assertGreater(len(windows_run.parts(text)), 0, name)


class Judged(unittest.TestCase):
    WANTED = {"a": "exit=0", "b": "exit=1", "c": "exit=2"}

    def test_another_text_a_missing_part_and_one_that_nobody_expects(self):
        good, bad = windows_run.judged("x", self.WANTED, {"a": "exit=0", "b": "exit=0", "d": "exit=0"}, set())
        self.assertEqual((good, bad), (["small/x/a"], ["small/x/b", "small/x/c", "small/x/d"]))

    def test_a_part_that_is_left_out_is_neither(self):
        self.assertEqual(windows_run.judged("x", self.WANTED, {"a": "exit=0"}, {"x/b", "x/c"}), (["small/x/a"], []))

    def test_the_parts_that_wine_leaves_out_exist(self):
        for name in windows_run.POWERSHELL:
            folder, _, part = name.partition("/")
            text = (windows_run.TESTS / windows_run.SMALL[folder] / "expected.txt").read_text(encoding="utf-8")
            self.assertIn(part, windows_run.parts(text))


if __name__ == "__main__":
    unittest.main()
