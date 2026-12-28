# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of guizo_tools/lists.py: a list goes on in the files of its folder, and the changelog in guizo/changes."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from guizo_tools import lists

LIST = 'schema = 1\nowned = ["guizo/"]\n\n[[divergence]]\npath = "a"\n'
LOG = "# Changelog\n\nWords.\n\n## Unreleased\n\n### Added\n\n- One.\n\n### Fixed\n\n- Two.\n\n## 0.1, of 2026-12-26\n\n### Fixed\n\n- Old.\n"


class InAFolder(unittest.TestCase):
    def setUp(self) -> None:
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)

    def keep(self, name: str, text: str) -> Path:
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")
        return path


class ReadTest(InAFolder):
    def test_the_entries_of_the_folder_stand_behind_by_their_numbers(self) -> None:
        path = self.keep("policy.toml", LIST)
        for name in ("b", "100", "99"):
            self.keep(f"policy/{name}.toml", f'[[divergence]]\npath = "{name}"\n')
        self.keep("policy/notes.md", "no list\n")
        read = lists.read(path)
        self.assertEqual([it["path"] for it in read["divergence"]], ["a", "99", "100", "b"])
        self.assertEqual((read["schema"], read["owned"]), (1, ["guizo/"]))

    def test_a_list_without_a_folder(self) -> None:
        self.assertEqual(lists.read(self.keep("policy.toml", LIST))["divergence"], [{"path": "a"}])

    def test_a_file_of_the_folder_may_only_add_entries(self) -> None:
        """Else a pull request could let itself change what the policy settles, where nobody looks for it."""
        path = self.keep("policy.toml", LIST)
        for text in ('owned = ["antt/"]\n', "schema = 2\n", 'divergence = ["a"]\n', '[[owned]]\npath = "a"\n', '[[another]]\npath = "a"\n', "divergence = []\n", "[["):
            self.keep("policy/7.toml", text)
            with self.subTest(text), self.assertRaisesRegex(lists.Unfit, "7.toml"):
                lists.read(path)


class ChangelogTest(InAFolder):
    def test_each_line_stands_at_the_end_of_its_kind(self) -> None:
        self.keep(lists.CHANGELOG, LOG)
        self.keep("guizo/changes/12.md", "### Fixed\n\n- Four.\n  - More.\n\n### Changed\n\n- Five.\n")
        self.keep("guizo/changes/9.md", "### Fixed\n\n- Three.\n")
        said = LOG.replace("- Two.\n", "- Two.\n- Three.\n- Four.\n  - More.\n").replace("### Fixed\n\n- Two", "### Changed\n\n- Five.\n\n### Fixed\n\n- Two")
        self.assertEqual(lists.changelog(self.root), said)
        self.assertEqual(lists.fold(self.root), ["12.md", "9.md"])
        self.assertEqual((self.root / lists.CHANGELOG).read_text(encoding="utf-8"), said)
        self.assertEqual(lists.fold(self.root), [])
        self.assertEqual(lists.changelog(self.root), said)

    def test_words_before_the_kinds_stay(self) -> None:
        self.keep(lists.CHANGELOG, LOG.replace("## Unreleased\n", "## Unreleased\n\nA sentence.\n"))
        self.keep("guizo/changes/9.md", "### Added\n\n- Three.\n")
        self.assertIn("## Unreleased\n\nA sentence.\n\n### Added\n\n- One.\n- Three.\n\n### Fixed\n", lists.changelog(self.root))

    def test_after_a_version_the_part_begins_again(self) -> None:
        self.keep(lists.CHANGELOG, "# Changelog\n\nWords.\n\n## 0.1, of 2026-12-26\n\n- Old.\n")
        self.keep("guizo/changes/9.md", "### Added\n\n- Three.\n")
        self.assertEqual(lists.changelog(self.root), "# Changelog\n\nWords.\n\n## Unreleased\n\n### Added\n\n- Three.\n\n## 0.1, of 2026-12-26\n\n- Old.\n")

    def test_a_line_of_another_kind_is_an_error(self) -> None:
        self.keep(lists.CHANGELOG, LOG)
        for text in ("- No kind.\n", "### Another\n\n- One.\n", "### Fixed\n\nWords.\n", "## 0.2\n"):
            self.keep("guizo/changes/9.md", text)
            with self.subTest(text), self.assertRaisesRegex(lists.Unfit, "guizo/changes/9.md"):
                lists.changelog(self.root)


if __name__ == "__main__":
    unittest.main()
