# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of guizo_tools/releases.py, which writes the table of the compilers to download."""

from __future__ import annotations

import copy
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "guizo/tools"))

from guizo_tools import records, releases  # noqa: E402

FIRST = ("toolchain-run-51411956814.json", "toolchain-run-51479917455.json")


class Table(unittest.TestCase):
    def two(self) -> list[tuple[str, dict]]:
        return [(name, copy.deepcopy(records.load(ROOT / records.FOLDER / name))) for name in FIRST]

    def section(self, found: list[tuple[str, dict]]) -> str:
        with mock.patch.object(releases, "packed", lambda root: found):
            return releases.section(ROOT)

    def test_each_compiler_has_a_row_with_its_numbers(self) -> None:
        text = self.section(self.two())
        self.assertIn("| `v0.1.0-alpha.1` | 313,741,705 | 633,022,305 | 573,777,953 | 3,275,348 |\n", text)
        self.assertIn("| `v0.1.0-alpha.2` | 604 | 23 | 6, 5, 4 and 5 | 2, 1, 1 and 1 | 29 |\n", text)
        self.assertIn("on Ubuntu 24.04, Debian 12, Fedora 43 and Ubuntu 22.04, in this order", text)
        self.assertIn("`v0.1.0-alpha.1` on 2026-12-23 by [run 51411956814]", text)

    def test_a_command_that_a_compiler_did_not_have_is_said(self) -> None:
        self.assertIn("| 7, 4, 6 and 6 | There was none | 32 |\n", self.section(self.two()))

    def test_a_command_that_one_system_left_out_is_an_error(self) -> None:
        found = self.two()
        found[1][1]["tried"][2]["commands"] = []
        with self.assertRaisesRegex(ValueError, "v0.1.0-alpha.2: prove was not tried on every system"):
            self.section(found)

    def test_other_systems_are_an_error(self) -> None:
        found = self.two()
        found[1][1]["tried"].reverse()
        with self.assertRaisesRegex(ValueError, "not all tried on the same systems"):
            self.section(found)

    def test_a_run_after_the_one_that_is_offered_is_left_out(self) -> None:
        offered = records.load(ROOT / records.RELEASED)["record"]
        self.assertEqual(releases.packed(ROOT)[-1][0], offered)
        with mock.patch.object(records, "load", lambda path: {"record": FIRST[1]} if path.name == "released.toml" else {}):
            self.assertEqual([name for name, _ in releases.packed(ROOT)], list(FIRST))


class Page(unittest.TestCase):
    def test_only_what_is_between_the_marks_changes(self) -> None:
        with mock.patch.object(releases, "section", lambda root: "new\n"):
            text = releases.page(ROOT, f"before\n{releases.START}old\n{releases.END}after\n")
        self.assertEqual(text, f"before\n{releases.START}new\n{releases.END}after\n")

    def test_a_page_without_its_marks_is_an_error(self) -> None:
        for text in ("none\n", releases.START, releases.END + releases.START, releases.START * 2 + releases.END):
            with self.subTest(text=text), self.assertRaisesRegex(ValueError, "two marks"):
                releases.page(ROOT, text)


if __name__ == "__main__":
    unittest.main()
