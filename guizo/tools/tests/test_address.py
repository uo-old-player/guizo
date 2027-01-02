# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from guizo_tools import address  # noqa: E402

ROOT = Path(__file__).resolve().parents[3]
OLD, NEW = "old-org/tool", "new-org/tool"
REGISTRY = f'schema = 1\nnow = "{OLD}"\nfirst = "{OLD}"\nlast_run = 100\n'
PAGE = f"""Clone https://github.com/{OLD}.git, or see `gh release download --repo {OLD}`.
[New issue](https://github.com/{OLD}/issues), [ideas](https://github.com/{OLD}/labels/first), [all](https://github.com/{OLD}/actions/workflows/a.yml).
[Issue 7](https://github.com/{OLD}/issues/7), [pull request 8](https://github.com/{OLD}/pull/8), [run 9](https://github.com/{OLD}/actions/runs/9),
[a commit](https://github.com/{OLD}/commit/abc). Not {OLD}-site, and not very-{OLD}.
"""


class AddressTest(unittest.TestCase):
    def setUp(self) -> None:
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name, text in {address.FILE: REGISTRY, "README.md": PAGE, "CHANGELOG.md": PAGE, "guizo/changes/1.md": PAGE, "other.md": "Nothing.\n"}.items():
            (self.root / name).parent.mkdir(parents=True, exist_ok=True)
            (self.root / name).write_bytes(text.encode())
        for command in (["init", "-q"], ["add", "."]):
            subprocess.run(["git", "-C", str(self.root), *command], check=True, capture_output=True)

    def text(self, name: str) -> str:
        return (self.root / name).read_bytes().decode()

    def test_what_sends_a_reader_there_moves_and_what_happened_stays(self) -> None:
        self.assertEqual(address.move(self.root, NEW), ["README.md", address.FILE])
        page = self.text("README.md").splitlines()
        self.assertEqual(page[:2], PAGE.replace(OLD, NEW).splitlines()[:2])
        self.assertEqual(page[2:], PAGE.splitlines()[2:])
        self.assertEqual([self.text(name) for name in ("CHANGELOG.md", "guizo/changes/1.md")], [PAGE, PAGE])
        self.assertEqual(address.read(self.root), address.Address(NEW, OLD, 100))

    def test_the_same_command_goes_back(self) -> None:
        address.move(self.root, NEW)
        address.move(self.root, OLD)
        self.assertEqual((self.text("README.md"), self.text(address.FILE)), (PAGE, REGISTRY))
        self.assertEqual(address.move(self.root, OLD), [])

    def test_a_name_that_is_none(self) -> None:
        for name in ("one", "a/b/c", "https://github.com/a/b", "a/b\nnow"):
            with self.subTest(name=name), self.assertRaisesRegex(ValueError, "not OWNER/NAME"):
                address.move(self.root, name)

    def test_a_run_is_where_it_was_made(self) -> None:
        place = address.Address(NEW, OLD, 100)
        self.assertEqual([place.run(100), place.run("101")], [f"https://github.com/{OLD}/actions/runs/100", f"https://github.com/{NEW}/actions/runs/101"])
        self.assertEqual((place.forge, place.issues), (f"https://github.com/{NEW}", f"https://github.com/{OLD}/issues"))

    def test_only_the_note_on_the_front_page_names_the_first_repository(self) -> None:
        place = address.read(ROOT)
        found = address.pages(ROOT, place.first) if place.now != place.first else []
        for name in found:
            with self.subTest(page=name):
                self.assertEqual(name, ".github/README.md")
                lines = [it for it in (ROOT / name).read_text(encoding="utf-8").splitlines() if f"{place.first})" in it]
                self.assertEqual([it.startswith("> The project goes on here. ") for it in lines], [True])


if __name__ == "__main__":
    unittest.main()
