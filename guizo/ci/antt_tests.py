#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Runs tests of AnTT as antt/tools/par-tests/par_tests.py does, one program after another, and says how many passed.

    antt_tests.py run LOG SCOPE...    builds and runs what `cargo test SCOPE...` would, and adds what it prints to LOG
    antt_tests.py facts LOG           programs, passed, failed, ignored and alone, one a line, from a LOG

A test that failed only where its message says `[needs a calm machine]` runs once more by itself, and that run decides. The
line `alone` says how many passed so. SCOPE can't be `--doc`: those tests are no programs."""

import pathlib
import re
import subprocess
import sys
import tempfile

PAR_TESTS = "tools/par-tests/par_tests.py"
RESULT = re.compile(r"(?m)^test result: \S+ (\d+) passed; (\d+) failed; (\d+) ignored;")

SUMMARY = re.compile(r"(?m)^   \d+ test programs, \d+ at a time:")


def facts(log):
    """What a log says. A program's own count is its last one, since a test can print that of a program that it started."""
    programs = passed = failed = ignored = alone = 0
    # What comes before the first program has no count.
    parts = re.split(r"(?m)^ +(?=Running |Doc-tests )", log)[1:]
    for number, part in enumerate(parts, 1):
        counts = RESULT.findall(part)
        if not counts:
            # A program with a `main` of its own, or one that ended before it could count. PAR_TESTS says which failed, and a
            # log that stops inside a program has none of its last lines.
            stopped = number == len(parts) and not SUMMARY.search(part)
            programs, failed = programs + 1, failed + (stopped or "error: test failed, to rerun" in part)
            continue
        right, wrong, left = (int(it) for it in counts[-1])
        if ", again (" in part.split("\n", 1)[0]:
            # Its tests failed in the first run of the program, and are counted there.
            passed, failed, alone = passed + right, failed - right, alone + right
        else:
            programs, passed, failed, ignored = programs + 1, passed + right, failed + wrong, ignored + left
    return {"programs": programs, "passed": passed, "failed": failed, "ignored": ignored, "alone": alone}


def told(command, log):
    """Runs it, shows what it prints, adds that to the log, and gives its status."""
    with open(log, "a", encoding="utf-8") as out:
        process = subprocess.Popen(
            command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace"
        )
        for line in process.stdout:
            sys.stdout.write(line)
            sys.stdout.flush()
            out.write(line)
    return process.wait()


def main(arguments):
    if len(arguments) == 2 and arguments[0] == "facts":
        for name, value in facts(pathlib.Path(arguments[1]).read_text(encoding="utf-8")).items():
            print(f"{name}\t{value}")
        return 0
    if len(arguments) < 3 or arguments[0] != "run" or "--doc" in arguments:
        print(__doc__, file=sys.stderr)
        return 2
    log, scope = arguments[1], arguments[2:]
    with tempfile.TemporaryDirectory() as folder:
        programs = str(pathlib.Path(folder, "programs.json"))
        status = told([sys.executable, PAR_TESTS, "build", programs, "--", "--locked", *scope], log)
        return status or told([sys.executable, PAR_TESTS, "run", programs, "--pool", "1"], log)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
