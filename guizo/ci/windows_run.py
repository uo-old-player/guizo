#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""windows_run.py FOLDER RESULTS [--wine] [GROUP...]: runs the programs that windows.sh built, and compares what they print.

FOLDER is what windows.sh wrote. RESULTS gets `passed.txt` with one name for each thing that passed, `failed.txt` with those that
did not, `known.txt` with the programs that end in another way on Windows for a reason that is written down, `summary.md`, and
the output of each program. The groups are those of windows.sh, and without one all of them run. It exits 1 if anything failed,
or if nothing ran.

The tests and what they should print are upstream's, in rattle/tests/windows. This only starts them and puts the results together:
  small     each `run.cmd`, whose output has a part `== NAME` for each program. Each part is compared with the one in `expected.txt`.
  library   library/run.py
  std       std/run.ps1, and std/compare.py with std/differences.py
  programs  the same two, with programs/differences.py

--wine is for a machine with Linux: std/run_wine.py takes the place of run.ps1, and the parts that need PowerShell are left out.
Wine is not Windows, so what passes there is no record of anything. A program that ends on a breakpoint may spin there.
"""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

TESTS = Path(__file__).resolve().parents[2] / "rattle" / "tests" / "windows"
GROUPS = ("small", "library", "std", "programs")
# Each folder of the small programs, and where its `run.cmd` is.
SMALL = {"win": "", "imports": "imports", "callbacks": "callbacks", "gaps": "gaps", "signal": "signal", "image": "image"}
# The parts that call PowerShell, which Wine does not have.
POWERSHELL = {"imports/exports", "image/the DLL is not there"}
SECONDS = 1800


def parts(text: str) -> dict[str, str]:
    """The parts of an output that begin with `== NAME`, without carriage returns."""
    found: dict[str, str] = {}
    name = None
    for line in text.replace("\r", "").split("\n"):
        if line.startswith("== "):
            name = line[3:].strip()
            if name in found:
                raise ValueError(f"the part {name} is there twice")
            found[name] = ""
        elif name is not None:
            found[name] += line.rstrip() + "\n"
        elif line.strip():
            raise ValueError(f"there is a line before the first part: {line!r}")
    return {name: body.strip("\n") for name, body in found.items()}


def judged(folder: str, wanted: dict[str, str], got: dict[str, str], skip: set[str]) -> tuple[list[str], list[str]]:
    """The names of the parts that are as they should be, and of those that are not. A part that nobody expects is wrong too."""
    good, bad = [], []
    for name in [*wanted, *(name for name in got if name not in wanted)]:
        if f"{folder}/{name}" in skip:
            continue
        same = name in wanted and got.get(name) == wanted[name]
        (good if same else bad).append(f"small/{folder}/{name}")
    return good, bad


class Results:
    def __init__(self, folder: Path):
        self.folder = folder
        self.passed: list[str] = []
        self.failed: list[str] = []
        self.known: list[str] = []

    def keep(self, name: str, data: bytes) -> str:
        """Writes an output down, and gives it back as text."""
        (self.folder / name).write_bytes(data)
        return data.decode("utf-8", "replace")


def ran(command: list[str], **options) -> bytes:
    """What a command writes to its output. What it writes as an error goes to the log of the run."""
    print("+", *command, flush=True)
    try:
        return subprocess.run(command, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, timeout=SECONDS, check=False, **options).stdout
    except subprocess.TimeoutExpired as late:
        # What did not come is missing in the comparison, so this is a failure there.
        print(f"no end after {SECONDS} s", flush=True)
        return late.stdout or b""


def small(folder: Path, results: Results, wine: bool) -> None:
    for name, place in SMALL.items():
        script, programs = TESTS / place / "run.cmd", folder / "small" / name
        if wine:
            words = ["wine", "cmd", "/d", "/c", *("Z:" + str(it).replace("/", "\\") for it in (script, programs))]
        else:
            words = ["cmd", "/d", "/c", str(script), str(programs)]
        text = results.keep(f"small-{name}.txt", ran(words, cwd=programs))
        try:
            got = parts(text)
        except ValueError as problem:
            print(f"FAIL small/{name}: {problem}")
            results.failed.append(f"small/{name}")
            continue
        wanted = parts((TESTS / place / "expected.txt").read_text(encoding="utf-8"))
        good, bad = judged(name, wanted, got, POWERSHELL if wine else set())
        results.passed += good
        results.failed += bad
        for it in bad:
            part = it.split("/", 2)[2]
            print(f"FAIL {it}\n--- wanted\n{wanted.get(part)}\n--- got\n{got.get(part)}")


def library(folder: Path, results: Results, wine: bool) -> None:
    text = results.keep("library.txt", ran([sys.executable, "-B", str(TESTS / "library" / "run.py"), str(folder / "library"),
                                            *(["wine"] if wine else [])]))
    print(text)
    results.passed += [f"library/{name}" for name in re.findall(r"^ok   (\w+)", text, re.MULTILINE)]
    results.failed += [f"library/{name}" for name in re.findall(r"^FAIL (\w+)", text, re.MULTILINE)]


def compared(group: str, folder: Path, results: Results, wine: bool, more: list[str]) -> None:
    """The programs that Linux runs too."""
    programs, seen = folder / group, results.folder / f"{group}.results"
    (programs / "cwd").mkdir(exist_ok=True)
    if wine:
        lines = ran([sys.executable, "-B", str(TESTS / "std" / "run_wine.py"), str(programs)],
                    env=dict(os.environ, WINE=shutil.which("wine") or "wine"))
    else:
        lines = ran(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(TESTS / "std" / "run.ps1"), str(programs)])
    seen.write_bytes(lines)
    tests = TESTS.parents[1] / "library" / "std" / "tests" if group == "std" else TESTS.parents[1]
    text = results.keep(f"{group}.txt", ran([sys.executable, "-B", str(TESTS / "std" / "compare.py"), str(programs / "manifest.json"),
                                             str(seen), str(tests), *more]))
    print("\n".join(line for line in text.splitlines() if not line.startswith(("ok ", "skip "))))
    results.passed += [f"{group}/{name}" for name in re.findall(r"^ok   (\S+)", text, re.MULTILINE)]
    results.known += [f"{group}/{name}" for name in re.findall(r"^known (\S+)", text, re.MULTILINE)]
    results.failed += [f"{group}/{name}" for name in re.findall(r"^FAIL (\S+)", text, re.MULTILINE)]
    if "programs as they should be" not in text:
        results.failed.append(f"{group}/the comparison")


def main() -> int:
    words = [it for it in sys.argv[1:] if it != "--wine"]
    wine = "--wine" in sys.argv
    if len(words) < 2 or not set(words[2:]) <= set(GROUPS):
        print("usage: windows_run.py FOLDER RESULTS [--wine] [GROUP...]", file=sys.stderr)
        return 2
    folder, where = Path(words[0]).resolve(), Path(words[1]).resolve()
    where.mkdir(parents=True, exist_ok=True)
    results = Results(where)
    counts = []
    for group in words[2:] or GROUPS:
        before = len(results.passed), len(results.known), len(results.failed)
        if group == "small":
            small(folder, results, wine)
        elif group == "library":
            library(folder, results, wine)
        elif group == "std":
            compared("std", folder, results, wine, [str(TESTS / "std" / "differences.py")])
        else:
            compared("programs", folder, results, wine, [str(TESTS / "programs" / "differences.py")])
        after = len(results.passed), len(results.known), len(results.failed)
        if after == before:
            results.failed.append(f"{group}/nothing ran")
            after = len(results.passed), len(results.known), len(results.failed)
        counts.append((group, *(new - old for new, old in zip(after, before, strict=True))))
    for name in ("passed", "known", "failed"):
        (where / f"{name}.txt").write_text("".join(f"{it}\n" for it in getattr(results, name)), encoding="utf-8", newline="\n")
    system = "Wine, which is not Windows" if wine else "Windows"
    lines = [f"### The programs for Windows, on {system}", "", "| Group | As they should be | Known to differ | Not as they should be |",
             "|---|---|---|---|", *(f"| {group} | {good} | {known} | {bad} |" for group, good, known, bad in counts)]
    lines += ["", *(f"- `{it}` is not as it should be" for it in results.failed)] if results.failed else []
    (where / "summary.md").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(f"windows: {len(results.passed)} passed, {len(results.known)} known to differ, {len(results.failed)} failed")
    return 1 if results.failed or not results.passed else 0


if __name__ == "__main__":
    sys.exit(main())
