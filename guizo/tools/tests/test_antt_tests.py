# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import importlib.util
import pathlib
import unittest

FILE = pathlib.Path(__file__).resolve().parents[2] / "ci" / "antt_tests.py"
spec = importlib.util.spec_from_file_location("antt_tests", FILE)
antt_tests = importlib.util.module_from_spec(spec)
spec.loader.exec_module(antt_tests)

TAIL = "0 measured; 0 filtered out; finished in 1.0s\n"
RIGHT = "     Running unittests src/lib.rs (/w/a-1)\ntest result: ok. 10 passed; 0 failed; 2 ignored; " + TAIL
# The first count is what a program printed that a test started.
WRONG = (
    "     Running tests/b.rs (/w/b-1)\ntest result: FAILED. 0 passed; 1 failed; 0 ignored; " + TAIL
    + "test result: FAILED. 6 passed; 2 failed; 1 ignored; " + TAIL
)
AGAIN = "     Running tests/b.rs, again (/w/b-1)\ntest result: ok. 2 passed; 0 failed; 0 ignored; " + TAIL


class Facts(unittest.TestCase):
    def of(self, log):
        return tuple(antt_tests.facts("   Compiling a\n" + log).values())

    def test_each_program_is_counted_once(self):
        self.assertEqual(self.of(RIGHT + WRONG), (2, 16, 2, 3, 0))

    def test_what_passes_alone_failed_only_beside_the_others(self):
        self.assertEqual(self.of(RIGHT + WRONG + AGAIN), (2, 18, 0, 3, 2))

    def test_what_fails_alone_too_stays_failed(self):
        again = AGAIN.replace("ok. 2 passed; 0 failed", "FAILED. 1 passed; 1 failed")
        self.assertEqual(self.of(WRONG + again), (1, 7, 1, 1, 1))

    def test_a_program_that_ends_before_its_count_failed(self):
        died = "     Running tests/c.rs (/w/c-1)\nsignal: 6\nerror: test failed, to rerun pass `-p c --test c`\n"
        self.assertEqual(self.of(died + RIGHT), (2, 10, 1, 2, 0))

    def test_a_program_with_a_main_of_its_own_has_no_count_and_did_not_fail(self):
        own = "     Running tests/d.rs (/w/d-1)\nd: ok\n"
        self.assertEqual(self.of(own + RIGHT), (2, 10, 0, 2, 0))
        self.assertEqual(self.of(RIGHT + own + "\n   2 test programs, 1 at a time: 3 s by the clock\n"), (2, 10, 0, 2, 0))

    def test_a_log_that_stops_inside_a_program_has_a_failure(self):
        self.assertEqual(self.of(RIGHT + "     Running tests/d.rs (/w/d-1)\nd: "), (2, 10, 1, 2, 0))

    def test_the_tests_of_the_documentation_count(self):
        log = "   Doc-tests antt_elab\n\nrunning 1 test\ntest result: ok. 1 passed; 0 failed; 0 ignored; " + TAIL
        self.assertEqual(self.of(RIGHT + log), (2, 11, 0, 2, 0))


if __name__ == "__main__":
    unittest.main()
