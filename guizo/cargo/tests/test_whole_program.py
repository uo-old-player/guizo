# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo build --release --whole-program`, with the stand-in of test_build.py for the compiler.

Run: python3 -m unittest discover -s tests -v
"""

import unittest

from test_build import Base


class WholeProgram(Base):
    def test_the_compiler_gets_it_and_the_program_is_built_again(self):
        folder = self.two_crates()
        self.assertEqual(self.build(folder, "--release")[0], 0)
        self.assertEqual(self.build(folder, "--release", "--whole-program")[0], 0)
        without, with_it = self.fake.commands("build")
        self.assertNotIn("--whole-program", without)
        self.assertEqual(with_it[with_it.index("-O3") + 1], "--whole-program")

    def test_it_needs_release(self):
        code, _, err = self.build(self.two_crates(), "--whole-program")
        self.assertEqual(code, 1)
        self.assertIn("it needs --release", err)
        self.assertEqual(self.fake.commands("build"), [])

    def test_a_program_with_foreign_code_is_refused_and_not_built_in_another_way(self):
        folder = self.project()
        self.fake.status = 1
        self.fake.say_err = NEEDS_IMAGE
        code, _, err = self.build(folder, "--release", "--whole-program")
        self.assertEqual(code, 1)
        self.assertIn("calls foreign code", err)
        self.assertEqual(self.fake.steps(), ["build"])


NEEDS_IMAGE = "error: the program calls foreign code through `getpid`, so it needs an `--image`\n"

if __name__ == "__main__":
    unittest.main()
