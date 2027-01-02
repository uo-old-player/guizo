# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo profile`, with the stand-in of test_build.py for the compiler and a script for `perf`.

Run: python3 -m unittest discover -s tests -v
"""

import os
import subprocess
import sys
import unittest
from pathlib import Path
from unittest import mock

from test_build import POSIX, Base, write
from test_cargo_guizo import cargo_guizo

# It writes down what it is asked, runs the program that it is given, and answers with the file `samples`.
PERF = '''#!%s
import pathlib, subprocess, sys
here, words = pathlib.Path(__file__).parent, sys.argv[1:]
with open(here / "asked", "a") as file:
    print(*words, file=file)
if (here / "refuses").exists():
    sys.exit("Error:\\nNo permission to enable cycles:u event.")
if words[0] == "record":
    if not (here / "loses").exists() or "trial" in words[words.index("-o") + 1]:
        pathlib.Path(words[words.index("-o") + 1]).write_text("data")
    sys.exit(subprocess.call(words[words.index("--") + 1:]))
print((here / "samples").read_text().replace("PROGRAM", (here / "program").read_text()), end="")
'''


@unittest.skipUnless(sys.platform.startswith("linux"), "`perf` is of Linux")
class Profile(Base):
    def setUp(self):
        super().setUp()
        self.bin = self.tmp / "bin"
        self.folder = self.project()

    def perf(self, samples=""):
        write(self.bin / "perf", PERF % sys.executable)
        (self.bin / "perf").chmod(0o755)
        write(self.bin / "samples", samples)
        write(self.bin / "program", str(self.folder / "target/release/hello"))
        os.environ["PATH"] = str(self.bin)

    def profile(self, *argv, program="exit 0"):
        """Runs the command, with a program that is a script."""
        built = cargo_guizo.build_crates

        def build(job, wanted):
            made = built(job, wanted)
            write(made[0], "#!/bin/sh\n%s\n" % program)
            Path(made[0]).chmod(0o755)
            return made
        with mock.patch.object(cargo_guizo, "build_crates", build):
            return self.run_in(self.folder, "profile", "--compiler", str(self.compiler), *argv)

    def asked(self):
        return (self.bin / "asked").read_text().splitlines()

    def test_the_functions_come_by_their_share_of_the_time(self):
        self.perf("  4011 hello::slow#f977f388d414fb6b (PROGRAM)\n" * 60 + "  4099 hello::main (PROGRAM)\n" * 30
                  + "  ffff memset (deleted) (/usr/lib/libc.so.6)\n" * 15 + "  0 [unknown] ([kernel.kallsyms])\n" * 15 + "\nnoise\n")
        code, out, err = self.profile()
        self.assertEqual(code, 0, err)
        self.assertEqual([line.split(None, 2) for line in out.splitlines()[1:5]],
                         [["50.0%", "60", "hello::slow"], ["25.0%", "30", "hello::main"],
                          ["12.5%", "15", "[unknown] (kernel.kallsyms)"], ["12.5%", "15", "memset (deleted) (libc.so.6)"]])
        self.assertIn("120 samples.", out)
        self.assertNotIn("So few", out)

    def test_top_leaves_the_rest_in_one_line(self):
        self.perf("  1 a (PROGRAM)\n" * 6 + "  2 b (PROGRAM)\n" * 3 + "  3 c (PROGRAM)\n")
        code, out, _ = self.profile("--top", "1")
        self.assertEqual(code, 0)
        self.assertIn("  40.0%        4  in 2 more functions", out)
        self.assertNotIn(" b\n", out)
        self.assertIn("So few say little", out)

    def test_it_is_a_release_build_and_the_program_gets_its_words_and_gives_its_status(self):
        self.perf("  1 a (PROGRAM)\n")
        code, out, err = self.profile("--", "one", "two words", program='echo "$#" > given; exit 7')
        self.assertEqual(code, 7, err)
        self.assertEqual((self.folder / "given").read_text(), "2\n")
        self.assertIn(" a\n", out)
        self.assertTrue(any("-O3" in words for words, _ in self.fake.calls))
        self.assertIn("(exit status: 7)", err)

    def test_without_perf_it_says_how_to_install_it(self):
        code, _, err = self.profile()
        self.assertEqual(code, 1)
        self.assertIn("needs the program `perf`", err)
        self.assertIn("sudo apt install linux-tools-generic", err)

    def test_a_perf_that_may_not_measure_is_found_out_before_the_program_runs(self):
        self.perf()
        write(self.bin / "refuses", "")
        write(self.tmp / "paranoid", "4\n")
        with mock.patch.object(cargo_guizo, "_PERF_PARANOID", self.tmp / "paranoid"):
            code, _, err = self.profile(program="touch ran")
        self.assertEqual(code, 1)
        self.assertIn("paranoid is 4. With 2 a user may measure their own programs", err)
        self.assertFalse((self.folder / "ran").exists())
        write(self.tmp / "paranoid", "1\n")
        with mock.patch.object(cargo_guizo, "_PERF_PARANOID", self.tmp / "paranoid"):
            code, _, err = self.profile()
        self.assertEqual(code, 1)
        self.assertIn("does not work here (exit status: 1): Error:", err)

    def test_no_samples_is_a_failure_and_no_empty_table(self):
        self.perf()
        code, out, err = self.profile()
        self.assertEqual((code, out), (101, ""))
        self.assertIn("the program ended too soon", err)
        write(self.bin / "loses", "")
        code, _, err = self.profile()
        self.assertEqual(code, 1)
        self.assertIn("left no", err)


@unittest.skipUnless(os.environ.get("RATTLE_COMPILER") and POSIX, "set RATTLE_COMPILER to run it")
class RealPerf(unittest.TestCase):
    def test_the_slow_function_is_the_first(self):
        import tempfile
        from test_cargo_guizo import SCRIPT
        with tempfile.TemporaryDirectory() as tmp:
            write(Path(tmp) / "app/src/main.rt", '''#![dialect(Rust)]
use std::hint::black_box;
#[inline(never)]
fn slow(n: u64) -> u64 {
    let mut sum: u64 = 0;
    let mut i: u64 = 0;
    while i < n { sum = sum ^ black_box(i); i += 1; }
    sum
}
fn main() { println!("{}", slow(400000000)); }
''')
            done = subprocess.run([sys.executable, str(SCRIPT), "profile"], cwd=Path(tmp) / "app", capture_output=True,
                                  text=True, encoding="utf-8")
        if "`perf`" in done.stderr or "may not measure here" in done.stderr or "does not work here" in done.stderr:
            self.skipTest(done.stderr.strip().splitlines()[-1])
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        self.assertIn("app::slow", done.stdout.splitlines()[2])


if __name__ == "__main__":
    unittest.main()
