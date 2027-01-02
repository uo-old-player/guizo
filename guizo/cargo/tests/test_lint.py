# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo lint`, with the stand-in of test_build.py for the compiler.

Run: python3 -m unittest discover -s tests -v
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import real_compiler
from test_build import Base, write
from test_cargo_guizo import SCRIPT, cargo_guizo

WARNING = "warning: unused variable: `%s` [unused_variables]\n --> src/main.rt:1:1\n\n"


class Lint(Base):
    def setUp(self):
        super().setUp()
        self.found = {}  # the names of the unused variables of a crate
        self.answer = None

        def compiler(command, cwd):
            self.fake.calls.append((list(command), Path(cwd)))
            if self.answer:
                return self.answer
            text = "".join(WARNING % name for name in self.found.get(command[command.index("--crate-name") + 1], []))
            write(Path(cwd) / command[command.index("--output") + 1], text)
            return 0, "", text + ("found %d warnings\n" % text.count("warning: ") if text else "")
        patcher = mock.patch.object(cargo_guizo, "run_compiler", compiler)
        patcher.start()
        self.addCleanup(patcher.stop)

    def lint(self, folder, *argv):
        return self.run_in(folder, "lint", "--compiler", str(self.compiler), *argv)

    def test_each_crate_of_the_package_is_looked_at(self):
        folder = self.two_crates()
        self.found = {"app_a": ["one"], "app": ["two", "three"]}
        code, _, err = self.lint(folder)
        self.assertEqual(code, 0, err)
        self.assertEqual(sorted(c[2] for c in self.fake.commands("lint")),
                         ["crates/app_a/src/lib.rt", "crates/app_b/src/lib.rt", "src/main.rt"])
        for name in ("one", "two", "three"):
            self.assertIn("unused variable: `%s`" % name, err)
        self.assertIn("Finished `app`, `app_a`, `app_b`: 3 warnings", err)

    def test_deny_makes_a_warning_a_failure_and_silence_none(self):
        folder = self.project()
        self.assertEqual(self.lint(folder, "--deny")[0], 0)
        self.found = {"hello": ["one"]}
        self.assertEqual(self.lint(folder)[0], 0)
        self.assertEqual(self.lint(folder, "--deny")[0], 101)

    def test_a_lint_that_the_source_denies_is_a_failure(self):
        self.answer = 1, "", "error: unused variable: `one` [unused_variables]\n"
        code, _, err = self.lint(self.project())
        self.assertEqual(code, 101)
        self.assertIn("error: unused variable: `one`", err)
        self.assertIn("with errors", err)

    def test_a_compiler_without_lint_is_named(self):
        self.answer = 1, "", "usage: rattle STEP --crate-name NAME --output FILE [OPTION]... INPUT...\n"
        code, _, err = self.lint(self.project())
        self.assertEqual(code, 1)
        self.assertIn("has no `lint`: the compiler of an archive packed after v0.1.0-alpha.7 has it", err)
        self.assertNotIn("usage: rattle", err)


@unittest.skipUnless(os.environ.get("RATTLE_COMPILER"), "set RATTLE_COMPILER to run it")
class RealCompiler(unittest.TestCase):
    def test_the_warnings_of_the_compiler(self):
        with tempfile.TemporaryDirectory() as tmp:
            write(Path(tmp) / "app/src/main.rt", "fn main() {\n    let left = 3;\n}\n")
            done = subprocess.run([sys.executable, str(SCRIPT), "lint", "--deny"], cwd=Path(tmp) / "app",
                                  capture_output=True, text=True, encoding="utf-8")
        if "has no `lint`" in done.stderr:
            self.skipTest(real_compiler.LATER + "it has no `lint`")
        self.assertEqual(done.returncode, 101, done.stdout + done.stderr)
        self.assertIn("unused variable: `left` [unused_variables]", done.stdout + done.stderr)
        self.assertIn("Finished `app`: 1 warning", done.stderr)


if __name__ == "__main__":
    unittest.main()
