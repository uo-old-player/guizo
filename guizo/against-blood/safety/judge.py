#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Asks each compiler about each case, runs what it accepts, and writes down what was seen.

usage: judge.py SAFETY WORK OUTPUT.json [CASE]...
"""
import json, os, pathlib, shutil, signal, subprocess, sys

safety, work, output = (pathlib.Path(p).resolve() for p in sys.argv[1:4])
only = sys.argv[4:]
arguments = {"08_sort_loses_a_number": [[], ["again"]], "09_split_loses_a_cent": [[], ["again"]]}


def call(argv, cwd=None, seconds=300):
    try:
        done = subprocess.run(argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=seconds)
    except subprocess.TimeoutExpired:
        return {"exit": "timeout", "says": ""}
    code = done.returncode
    return {"exit": signal.Signals(-code).name if code < 0 else code, "says": done.stdout.decode(errors="replace").strip()[:3000]}


def tool(steps, program, runs, cwd=None):
    """Each step in turn. The program runs, once for each list of arguments, if the last step wrote it."""
    seen = {}
    program = pathlib.Path(program)
    program.unlink(missing_ok=True)
    for name, argv in steps:
        seen[name] = call(argv, cwd)
    seen["runs"] = []
    if program.exists():
        program.chmod(0o755)
        seen["runs"] = [{"arguments": a, **call([str(program), *a], seconds=60)} for a in runs]
    return seen


found = json.loads(output.read_text()) if output.exists() and only else {}
for folder in sorted(p for p in safety.iterdir() if p.is_dir()):
    if only and folder.name not in only:
        continue
    found[folder.name] = {}
    runs = arguments.get(folder.name, [[]])
    for kind in ("bad", "good"):
        if not (folder / kind).exists():
            continue
        here = work / folder.name / kind
        shutil.rmtree(here, ignore_errors=True)
        shutil.copytree(folder / kind, here)
        entry = found[folder.name][kind] = {}
        out = str(here / "program")
        entry["blood"] = tool([("check", ["blood", "check"]), ("build", ["blood", "build", "--release", "-o", out + ".blood"])],
                              out + ".blood", runs, here / "blood")
        if entry["blood"]["runs"]:
            entry["blood-asan"] = tool([("build", ["blood", "build", "--asan", "-o", out + ".asan"])], out + ".asan", runs, here / "blood")
        if (here / "main.rs").exists():
            rs = str(here / "main.rs")
            entry["rust"] = tool([("build", ["rustc", "--edition", "2024", "-O", "-o", out + ".rust", rs])], out + ".rust", runs)
            entry["guizo-rust-dialect"] = tool([("check", ["guizo", "check", "--name", "dialect", rs]),
                                                ("build", ["guizo", "build", "--release", "--name", "dialect", "-o", out + ".dialect", rs])], out + ".dialect", runs)
        if (here / "guizo").exists():
            entry["guizo"] = tool([("prove", ["guizo", "prove", "-o", out + ".guizo", str(here / "guizo")])], out + ".guizo", runs)
            entry["guizo-unproved"] = tool([("build", ["guizo", "build", "--release", "-o", out + ".unproved", str(here / "guizo")])], out + ".unproved", runs)
        for name, seen in entry.items():
            steps = " ".join(f"{k}={v['exit']}" for k, v in seen.items() if k != "runs")
            print(f"{folder.name} {kind} {name}: {steps} | " + " | ".join(f"run{r['arguments'] or ''} {r['exit']}: {r['says'][:110]!r}" for r in seen["runs"]), flush=True)
    output.write_text(json.dumps(found, indent=1, ensure_ascii=False))
