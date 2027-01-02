# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests for fmt and doc. A script takes the place of the formatter and of the page writer, so nothing is compiled.

Run: python3 -m unittest discover -s tests -v
"""

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

from test_build import POSIX, Base, write

# Removes the spaces at the end of the lines, and refuses a file that says so.
FORMATTER = """import pathlib, sys
status = 0
for name in sys.argv[1:]:
    path = pathlib.Path(name)
    text = path.read_text()
    if "REFUSE" in text:
        status = 1
        continue
    path.write_text("".join(line.rstrip() + "\\n" for line in text.splitlines()))
sys.exit(status)
"""
PAGES = """import pathlib, sys
pathlib.Path(sys.argv[2], "index.html").write_text(sys.argv[1])
"""


@unittest.skipUnless(POSIX, "the stand-ins are scripts")
class FmtAndDoc(Base):
    def tool(self, variable, text):
        path = self.tmp / variable.lower()
        path.write_text("#!%s\n%s" % (sys.executable, text), encoding="utf-8")
        path.chmod(0o755)
        patcher = mock.patch.dict(os.environ, {variable: str(path)})
        patcher.start()
        self.addCleanup(patcher.stop)

    def untidy(self):
        folder = self.project()
        source = folder / "src/main.rt"
        write(source, "fn main() {}   \n")
        write(folder / "target/old.rt", "kept   \n")
        return folder, source

    def test_fmt_lays_out_the_sources_and_not_target(self):
        self.tool("GUIZO_FMT", FORMATTER)
        folder, source = self.untidy()
        code, _, err = self.run_in(folder, "fmt")
        self.assertEqual(code, 0, err)
        self.assertEqual(source.read_text(), "fn main() {}\n")
        self.assertEqual((folder / "target/old.rt").read_text(), "kept   \n")

    def test_check_writes_nothing_and_names_the_file(self):
        self.tool("GUIZO_FMT", FORMATTER)
        folder, source = self.untidy()
        code, out, _ = self.run_in(folder, "fmt", "--check")
        self.assertEqual(code, 1)
        self.assertIn("Diff in src/main.rt", out)
        self.assertEqual(source.read_text(), "fn main() {}   \n")
        self.assertEqual(self.run_in(folder, "fmt")[0], 0)
        self.assertEqual(self.run_in(folder, "fmt", "--check")[0], 0)

    def test_a_file_that_is_refused_is_a_failure(self):
        self.tool("GUIZO_FMT", FORMATTER)
        folder, source = self.untidy()
        write(source, "REFUSE\n")
        self.assertEqual(self.run_in(folder, "fmt")[0], 1)
        self.assertEqual(self.run_in(folder, "fmt", "--check")[0], 1)

    def test_a_link_is_not_formatted(self):
        self.tool("GUIZO_FMT", FORMATTER)
        folder, _ = self.untidy()
        outside = self.tmp / "outside.rt"
        outside.write_text("theirs   \n")
        (folder / "src/linked.rt").symlink_to(outside)
        self.assertEqual(self.run_in(folder, "fmt")[0], 0)
        self.assertEqual(outside.read_text(), "theirs   \n")

    def test_doc_writes_into_target(self):
        self.tool("GUIZO_DOC", PAGES)
        folder = self.project()
        code, _, err = self.run_in(folder, "doc")
        self.assertEqual(code, 0, err)
        self.assertEqual((folder / "target/doc/index.html").read_text(), str(folder))

    def test_doc_writes_through_no_link(self):
        self.tool("GUIZO_DOC", PAGES)
        folder = self.project()
        elsewhere = self.tmp / "elsewhere"
        elsewhere.mkdir()
        (folder / "target").symlink_to(elsewhere)
        self.assertNotEqual(self.run_in(folder, "doc")[0], 0)
        self.assertEqual(list(elsewhere.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
