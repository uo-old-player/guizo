# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of guizo/site/written.py, which writes the page of the repository and its pictures.

The links from that page to those of the site are tested in test_site.py, where the site is built.
"""

from __future__ import annotations

import html
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "guizo/site"))

import build  # noqa: E402
import written  # noqa: E402


class Repository(unittest.TestCase):
    """The files as they are kept, against what the rest of the repository says today."""

    @classmethod
    def setUpClass(cls) -> None:
        cls.files = written.files(ROOT)
        cls.page = cls.files[written.PAGE]

    def test_a_reader_is_told_when_the_project_works_elsewhere(self) -> None:
        self.assertEqual(written.moved(written.address.Address("a/b", "a/b", 1)), "")
        self.assertIn("[its first repository](https://github.com/a/b)", written.moved(written.address.Address("c/d", "a/b", 1)))

    def test_nothing_fell_behind(self) -> None:
        old = [name for name, text in self.files.items() if (ROOT / name).read_bytes() != text.encode("utf-8")]
        self.assertEqual(old, [], "write them again: python3 guizo/tools/run.py refresh")

    def test_no_picture_is_kept_that_nothing_writes(self) -> None:
        self.assertEqual(sorted(it.name for it in (ROOT / ".github").glob("*.svg")), sorted(Path(it).name for it in self.files if it.endswith(".svg")))

    def test_the_page_shows_each_picture_in_the_light_and_in_the_dark(self) -> None:
        shown = re.findall(r'<source media="\(prefers-color-scheme: dark\)" srcset="([^"]+)\.svg">\s*<img src="([^"]+)\.svg"[^>]* alt="[^"]+"', self.page)
        self.assertEqual([dark for dark, _ in shown], [f"{light}-dark" for _, light in shown])
        beside = {f".github/{name}.svg" for pair in shown for name in pair if "/" not in name}
        self.assertEqual(beside, {it for it in self.files if it.endswith(".svg")})
        self.assertEqual(len(shown) * 2, len(written.banner.pictures()))

    def test_a_picture_that_counts_the_corrections_comes_from_the_site(self) -> None:
        """So a correction changes no picture of the tree."""
        with mock.patch.object(written.banner, "corrected", lambda: 0):
            none = written.banner.pictures()
        changed = {name for name, drawn in written.banner.pictures().items() if drawn != none[name]}
        self.assertEqual({it for it in re.findall(rf'"{build.ADDRESS}readme/([^"]+)"', self.page)}, changed)
        self.assertFalse(changed & {Path(it).name for it in self.files})

    def test_the_page_has_the_words_of_the_other_pages(self) -> None:
        """Without the escapes of the site, and with nothing left to fill in."""
        self.assertNotIn("{{", self.page)
        for part in (build.told("Install"), build.told("Use"), build.told("See a proof fail"), build.told("Write your own")):
            self.assertIn(f"\n{part}\n", self.page)
        blocks = "".join(re.findall(r"^```\w+\n(.*?)^```$", self.page, re.S | re.M))
        self.assertEqual(html.unescape(blocks), blocks)

    def test_the_promise_is_that_of_the_example(self) -> None:
        source = (ROOT / "guizo/examples/installments/src/main.rt").read_text(encoding="utf-8")
        [promise] = re.findall(r"^```rust\n(.*?)\n```$", self.page, re.S | re.M)
        self.assertIn(f"\n{promise}\n{{\n", source)

    def test_the_error_is_cut_behind_the_promise(self) -> None:
        [shown] = re.findall(r"^```text\n(.*?)\n```$", self.page, re.S | re.M)
        refused = written.records.released(ROOT)["refused"]
        error, dots, goal = shown.splitlines()
        self.assertEqual((error, dots), (refused["error"], "..."))
        self.assertTrue(refused["goal"].startswith(goal.strip().removesuffix(" ...")), goal)
        self.assertTrue(goal.endswith("⟧ ..."), goal)



class Pieces(unittest.TestCase):
    def test_what_fell_behind_is_written_and_nothing_else(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("same.md", "old.md"):
                (root / name).write_text("as it was\n", encoding="utf-8", newline="\n")
            before = (root / "same.md").stat().st_mtime_ns
            with mock.patch.object(written, "files", return_value={"same.md": "as it was\n", "old.md": "as it is\n", "new.md": "it came\n"}):
                self.assertEqual(written.write(root), ["new.md", "old.md"])
                self.assertEqual(written.write(root), [])
            self.assertEqual((root / "old.md").read_text(encoding="utf-8"), "as it is\n")
            self.assertEqual((root / "same.md").stat().st_mtime_ns, before)

    def test_a_goal_without_a_promise_is_not_shown(self) -> None:
        with mock.patch.object(written.records, "released", return_value={"refused": {"error": "error", "goal": "goal without one"}}):
            with self.assertRaisesRegex(build.Unfit, "does not name a promise"):
                written.refusal(ROOT)


if __name__ == "__main__":
    unittest.main()
