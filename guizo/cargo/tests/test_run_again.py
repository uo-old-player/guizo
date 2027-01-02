# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `--failed`, `--slowest` and `--again` of `cargo guizo test`, and of which tests are not run again. The
programs for the filter are written here byte by byte, so nothing is compiled.

Run: python3 -m unittest discover -s tests -v
"""

import os
import platform
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from test_build import POSIX, Base, write
from test_cargo_guizo import cargo_guizo

X86_LINUX = sys.platform.startswith("linux") and platform.machine() == "x86_64"
# write(2, argv[2], 32); write(2, "\n", 1); exit_group(50): what the program of the tests does when one returned
RETURNS = bytes.fromhex("488b742418ba20000000bf02000000b8010000000f05"
                        "6a0a4889e6ba01000000bf02000000b8010000000f05bf32000000b8e70000000f05")


def asks(number):
    """The code that makes one system call with zeros."""
    return b"\xb8" + struct.pack("<I", number) + bytes.fromhex("31ff31f631d20f05")


def executable(folder, code):
    """A program of this machine code alone."""
    head = b"\x7fELF" + bytes([2, 1, 1]) + bytes(9)
    head += struct.pack("<HHIQQQIHHHHHH", 2, 62, 1, 0x400078, 64, 0, 0, 64, 56, 1, 0, 0, 0)
    size = 120 + len(code)
    path = Path(folder) / "program"
    path.write_bytes(head + struct.pack("<IIQQQQQQ", 1, 5, 0, 0x400000, 0x400000, size, size, 4096) + code)
    path.chmod(0o755)
    return path


@unittest.skipUnless(X86_LINUX, "the filter is for x86-64 Linux")
class TheFilter(unittest.TestCase):
    def ends(self, code, closed):
        with tempfile.TemporaryDirectory() as folder:
            status, out, err, returned = cargo_guizo.run_test(executable(folder, code), "0", folder, closed)
        return status, out + err, returned

    def test_a_program_that_asks_for_nothing_runs_as_it_does_without_the_filter(self):
        for closed in (True, False):
            self.assertEqual(self.ends(RETURNS, closed), (50, "", True))
            self.assertEqual(self.ends(RETURNS[-12:], closed), (50, "", False))  # `exit(50)`, and it did not return

    def test_a_program_that_asks_for_more_is_stopped(self):
        for name, number in (("read", 0), ("open", 2), ("socket", 41), ("clone", 56), ("execve", 59), ("getcwd", 79),
                             ("time", 201), ("clock_gettime", 228), ("openat", 257), ("getrandom", 318), ("execveat", 322)):
            with self.subTest(call=name):
                self.assertEqual(self.ends(asks(number) + RETURNS, True)[0], cargo_guizo._LOOKED_OUT)
        self.assertEqual(self.ends(asks(228) + RETURNS, False), (50, "", True))

    def test_a_call_of_32_bits_or_of_x32_is_stopped(self):
        self.assertEqual(self.ends(asks(0x40000001) + RETURNS, True)[0], cargo_guizo._LOOKED_OUT)


class Program:
    """A stand-in for `run_test`: `ends` has (status, whether it asks the system for more) by the id of a test."""

    def __init__(self, **ends):
        self.ends, self.ran = ends, []

    def __call__(self, program, number, folder, closed=False):
        status, asks_more = self.ends[number]
        if closed and asks_more:
            return cargo_guizo._LOOKED_OUT, "", "", False
        self.ran.append(number)
        return status, "", "", status == 50


@unittest.skipUnless(X86_LINUX, "a test is not run again on x86-64 Linux alone")
class NotAgain(Base):
    LIST = "a1 app::pure\na2 app::reads\na3 app::wrong\n"

    def setUp(self):
        super().setUp()
        fake = self.fake
        fake.lists_tests = True

        def compiler(command, cwd):
            done = fake(command, cwd)
            if command[1] == "test-list" and done[0] == 0:
                write(Path(cwd) / command[command.index("--output") + 1], self.LIST)
            return done
        self.patch("run_compiler", compiler)
        self.folder = self.project("app")
        self.tests = Program(a1=(50, False), a2=(50, True), a3=(132, False))
        self.patch("run_test", self.tests)

    def patch(self, name, value):
        patcher = mock.patch.object(cargo_guizo, name, value)
        patcher.start()
        self.addCleanup(patcher.stop)

    def ask(self, *argv):
        self.tests.ran.clear()
        code, out, err = self.run_in(self.folder, "test", "--compiler", str(self.compiler), *argv)
        return code, out, err, sorted(self.tests.ran)

    def test_what_passed_and_asked_for_nothing_is_not_run_again_and_not_called_a_pass(self):
        self.assertEqual(self.ask()[::3], (101, ["a1", "a2", "a3"]))
        code, out, _, ran = self.ask()
        self.assertEqual((code, ran), (101, ["a2", "a3"]))
        self.assertIn("test app::pure ... not run again\ntest app::reads ... ok\ntest app::wrong ... FAILED\n", out)
        self.assertIn("1 passed; 1 failed; 0 ignored; 0 filtered out; 1 not run again\n", out)
        self.assertIn("note: 1 test passed before and was not run again.", out)

    def test_again_runs_every_test(self):
        self.ask()
        code, out, _, ran = self.ask("--again")
        self.assertEqual((code, ran), (101, ["a1", "a2", "a3"]))
        self.assertNotIn("not run again", out)

    def test_another_program_environment_or_system_runs_it_again(self):
        self.ask()
        self.fake.program_text = "exit 1"
        write(self.folder / "src/main.rt", "fn main() { }\n")
        self.assertIn("a1", self.ask()[3])
        self.assertNotIn("a1", self.ask()[3])
        with mock.patch.dict(os.environ, {"SOMETHING": "new"}):
            self.assertIn("a1", self.ask()[3])
        self.assertIn("a1", self.ask()[3])
        system = os.uname()
        with mock.patch.object(os, "uname", lambda: os.uname_result(("Linux", "another") + tuple(system)[2:])):
            self.assertIn("a1", self.ask()[3])

    def test_a_crate_that_can_learn_something_unseen_always_runs(self):
        write(self.folder / "src/main.rt", 'fn main() {}\nextern "C" { fn now() -> u64; }\n')
        self.ask()
        self.assertIn("a1", self.ask()[3])

    def test_a_record_that_somebody_else_wrote_counts_for_nothing(self):
        self.ask()
        (self.tmp / "home/.cargo-guizo/build-key").write_bytes(b"k" * 32)
        self.assertIn("a1", self.ask()[3])

    def test_failed_runs_what_failed_until_it_passes(self):
        code, _, err, ran = self.ask("--failed")
        self.assertEqual((code, ran), (1, []))
        self.assertIn("no test here failed when it last ran", err)
        self.ask()
        self.assertEqual(self.ask("pure")[3], [])  # another test does not make this one forgotten
        self.assertEqual(self.ask("--failed")[::3], (101, ["a3"]))
        self.tests.ends["a3"] = (50, False)
        code, out, _, ran = self.ask("--failed")
        self.assertEqual((code, ran), (0, ["a3"]))
        self.assertIn("1 passed; 0 failed; 0 ignored; 2 filtered out", out)
        self.assertEqual(self.ask("--failed")[::3], (1, []))

    def test_slowest_names_as_many_as_it_is_asked_for(self):
        _, out, _, _ = self.ask("--slowest", "2")
        shown = out.split("the slowest of the 3 that ran, each with the start of its program:\n")[1].splitlines()
        self.assertEqual(len(shown), 2)
        self.assertRegex(shown[0], r"^ *[\d.]+ .?s  app::\w+$")

    def test_the_options_that_do_not_go_together_are_refused(self):
        for words in (["--failed", "--no-run"], ["--failed", "--doc"], ["--slowest", "1", "--test", "x"]):
            code, _, _, ran = self.ask(*words)
            self.assertEqual((code, ran), (1, []), words)


@unittest.skipUnless(POSIX, "the stand-in's programs are shell scripts")
class FailedPrograms(Base):
    """`--failed` for the programs of tests/, which run every time."""

    def test_only_the_program_that_failed_runs(self):
        folder = self.project("app")
        for name in ("one", "two"):
            write(folder / "tests" / (name + ".rt"), "fn main() {}\n")

        def program(path, _folder):
            ran.append(path.name)
            return "it failed" if "two" in path.name and failing else None
        ran, failing = [], True
        with mock.patch.object(cargo_guizo, "_run_integration_test", program):
            self.assertEqual(self.run_in(folder, "test", "--compiler", str(self.compiler))[0], 101)
            self.assertEqual(len(ran), 2)
            for wanted in (101, 0, 1):
                ran.clear()
                failing = wanted == 101
                self.assertEqual(self.run_in(folder, "test", "--failed", "--compiler", str(self.compiler))[0], wanted)
                self.assertEqual(len(ran), 0 if wanted == 1 else 1, ran)


if __name__ == "__main__":
    unittest.main()
