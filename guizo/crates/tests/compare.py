#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Builds each project beside this file twice, with Cargo and with Guizo, and compares what the two programs do.

  compare.py [--offline] [NAME]...

Both have to print the same bytes and end with the same status. The projects are ordinary ones: nothing in
them is written for Guizo. It needs Cargo, and an installation of Guizo in ~/.guizo or where GUIZO_HOME says.
"""
import argparse
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
FROM_CARGO = HERE.parent / "from-cargo"
CARGO_GUIZO = HERE.parents[1] / "cargo" / "cargo-guizo"
# The projects with tests of their own, which run too, and how many each one has.
OWN_TESTS = {"text": 2, "tasks": 2}


def run(*command, cwd):
    done = subprocess.run([str(c) for c in command], cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    said = done.stdout.decode("utf-8", "replace")
    if done.returncode != 0:
        sys.stdout.write(said[-6000:])
        raise SystemExit("compare: `%s` ended with %d" % (" ".join(map(str, command)), done.returncode))
    return said


def compare(name, offline):
    with tempfile.TemporaryDirectory(prefix="guizo-crates-") as folder:
        project = Path(folder).resolve() / name
        shutil.copytree(HERE / name, project, ignore=shutil.ignore_patterns("target"))
        network = ["--offline"] if offline else []
        run("cargo", "build", "--locked", *network, cwd=project)
        run(sys.executable, FROM_CARGO, *network, cwd=project)
        guizo = project / "target" / "guizo"
        begun = time.monotonic()
        run(sys.executable, CARGO_GUIZO, "build", cwd=guizo)
        took = time.monotonic() - begun
        ran = [subprocess.run([str(place / "target" / "debug" / name)], stdout=subprocess.PIPE,
                              stderr=subprocess.PIPE, timeout=60) for place in (project, guizo)]
        if (ran[0].returncode, ran[0].stdout) != (ran[1].returncode, ran[1].stdout):
            for one, who in zip(ran, ("Cargo", "Guizo")):
                print("%s: status %d\n%s%s" % (who, one.returncode, one.stdout.decode("utf-8", "replace"),
                                               one.stderr.decode("utf-8", "replace")[-2000:]))
            raise SystemExit("compare: %s does not do the same" % name)
        if not ran[0].stdout:
            raise SystemExit("compare: %s prints nothing, so nothing was compared" % name)
        tests = ""
        if name in OWN_TESTS:
            wanted = "%d passed; 0 failed" % OWN_TESTS[name]
            if wanted not in run(sys.executable, CARGO_GUIZO, "test", "-p", name, cwd=guizo):
                raise SystemExit("compare: the tests of %s did not all pass" % name)
            tests = ", and its own tests pass"
        print("%s: the same %d bytes, built in %.1f s%s" % (name, len(ran[0].stdout), took, tests), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("names", nargs="*", metavar="NAME")
    asked = parser.parse_args()
    names = asked.names or sorted(p.parent.name for p in HERE.glob("*/Cargo.toml"))
    for name in names:
        compare(name, asked.offline)
    print("compare: %d projects do the same with both" % len(names))


if __name__ == "__main__":
    main()
