# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""guizo/ci/stack.sh fails a test that calls exit(50), and guizo/ci/async.sh lets a test that it knows to fail end
in one way only. A stand-in takes the place of each compiler.

Run: python3 -m unittest tests.test_runners -v
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

CI = Path(__file__).resolve().parents[2] / "ci"

# The compiler of the stand-in toolchain: a step writes empty files, and the linked program has two tests. Test 1
# returns, so it creates the file of its second word. Test 2 calls exit(50).
COMPILER = """#!/usr/bin/env bash
step=$1 output=""
while [ $# -gt 0 ]; do
  case $1 in --output | --codegen-output | --export-output) : > "$2"; [ "$1" != --output ] || output=$2 ;; esac
  shift
done
case $step in
  test-list) printf '1 a::returns\\n2 a::exits\\n' > "$output" ;;
  link) printf '#!/bin/sh\\nif [ "$1" = 1 ] && [ -n "$2" ]; then : > "$2"; fi\\nexit 50\\n' > "$output"; chmod +x "$output" ;;
esac
"""
# rustc: a library is an empty file, and the tests are a program that passes both.
RUSTC = """#!/usr/bin/env bash
[ "$1" != --version ] || { echo "rustc 1.0 (x)"; exit; }
test=no
while [ $# -gt 0 ]; do
  case $1 in --test) test=yes ;; -o) output=$2 ;; esac
  shift
done
: > "$output"
[ $test = no ] || printf '#!/bin/sh\\necho running 2 tests\\necho "test returns ... ok"\\necho "test exits ... ok"\\n' > "$output"
chmod +x "$output"
"""


def write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")
    path.chmod(0o755)


@unittest.skipUnless(sys.platform == "linux", "the scripts run on Linux")
class StackTest(unittest.TestCase):
    def test_a_test_that_calls_exit_50_fails(self):
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            write(work / "home/bin/rattle", COMPILER)
            write(work / "home/toolchain/steps/layout", "BIN=built\nLIBRARY=core,alloc,std\n")
            write(work / "home/toolchain/root/built/library/std/std.rtg", "")
            write(work / "home/BUILD-INFO", "version: v1\n")
            write(work / "path/rustc", RUSTC)
            write(work / "crates/a/src/lib.rs", "")
            write(work / "list", "a:a:\n")
            run = subprocess.run(
                [CI / "stack.sh", work / "home", work / "crates", work / "list", work / "out"], capture_output=True,
                text=True, timeout=120, check=False, env=os.environ | {"PATH": f"{work / 'path'}:{os.environ['PATH']}"},
            )
            said = (work / "out/log/a.guizo.results").read_text(encoding="utf-8")
            self.assertEqual(said.split(), ["FAILED", "a::exits:", "status", "50", "ok", "a::returns"], run.stderr)
            self.assertEqual(run.returncode, 1, run.stdout)


@unittest.skipUnless(sys.platform == "linux", "the scripts run on Linux")
class AsyncTest(unittest.TestCase):
    def judged(self, reason: str) -> int:
        """How many errors `result` of async.sh counts for the test of KNOWN that ends for this reason."""
        script = (CI / "async.sh").read_text(encoding="utf-8")
        known = re.search(r"^KNOWN=\(\n.*?^\)\n", script, re.MULTILINE | re.DOTALL)[0]
        result = re.search(r"^result\(\) \{\n.*?^\}\n", script, re.MULTILINE | re.DOTALL)[0]
        name = re.search(r'"guizo ([^|]+)\|', known)[1]
        stubs = 'out=$1 failures=0\nfail() { failures=$((failures + 1)); }\nlog() { echo "$out/none"; }\n'
        with tempfile.TemporaryDirectory() as out:
            return int(subprocess.run(
                ["bash", "-euc", f'{stubs}{known}{result}result guizo "$2" "$3"\necho "$failures"', "-", out, name, reason],
                capture_output=True, text=True, timeout=60, check=True,
            ).stdout.split()[-1])

    def test_only_the_known_end_is_let_through(self):
        self.assertEqual(self.judged("panicked"), 0)
        for reason in ("took more than 60 s", "ignored", "ended with 50", "ran out of memory or stack"):
            with self.subTest(reason):
                self.assertEqual(self.judged(reason), 1)
        self.assertEqual(self.judged(""), 1, "a test of KNOWN that passes is an error")


if __name__ == "__main__":
    unittest.main()
