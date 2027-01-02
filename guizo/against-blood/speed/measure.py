#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Builds each program with each compiler, checks that all print the same bytes, and times them in turns.

usage: measure.py SOURCES WORK OUTPUT.json [ROUNDS]
Compilers come from PATH: rustc, blood, guizo, with GUIZO_HOME naming the folder of the last one.
"""
import hashlib, json, os, pathlib, shutil, statistics, subprocess, sys, time

sources, work, output = (pathlib.Path(p).resolve() for p in sys.argv[1:4])
rounds = int(sys.argv[4]) if len(sys.argv) > 4 else 10
home = pathlib.Path(os.environ["GUIZO_HOME"])
work.mkdir(parents=True, exist_ok=True)
package = work / "blood"  # Blood writes its cache beside the sources
shutil.rmtree(package, ignore_errors=True)
shutil.copytree(sources / "speed/blood", package)
programs = {"nbody": [], "spectral": [], "fannkuch": [], "matmul": [], "sort": [], "words": ["words.txt"], "words_secure": ["words.txt"], "json": ["tree.json"]}


def layout(key):
    for line in (home / "toolchain/steps/layout").read_text().splitlines():
        if line.startswith(key + "="):
            return line.split("=", 1)[1]


def guizo_whole(name, source, out):
    """What `guizo build --release` runs, with --whole-program added."""
    library = layout("LIBRARY")
    folder = home / "toolchain/root" / layout("BIN") / "library"
    return [str(home / "bin/rattle"), "build", "--unproved", "-O3", "--whole-program", "--crate-name", name, "--output", out,
            "--library-crates", library, *[f"{c}={folder}/{c}/{c}.rti" for c in library.split(",")],
            f"{name}={source},{layout('DEPS')}"]


def commands(name, out):
    # Only Blood has two programs for the words: its usual map has no random key, and the ones of the others do.
    rs = f"{sources}/speed/rs/{'words' if name == 'words_secure' else name}.rs"
    return {
        "rust": ["rustc", "--edition", "2024", "-O", "-o", out, rs],
        "rust-checked": ["rustc", "--edition", "2024", "-O", "-C", "overflow-checks=yes", "-C", "target-cpu=x86-64-v3", "-o", out, rs],
        "guizo": ["guizo", "build", "--release", "-o", out, rs],
        "guizo-whole": guizo_whole(name, rs, out),
        "blood": ["blood", "build", f"speed.{name}.main", "--release", "-o", out],
        "blood-o3-lto": ["blood", "build", f"speed.{name}.main", "--release", "--opt", "3", "--lto", "thin", "-o", out],
    }


def run(argv, stdout, cwd=None):
    """Wall, user and system seconds, peak memory in KB, and the exit code."""
    start = time.perf_counter()
    # GNU time reads the peak memory: a child of Python starts with the peak of Python itself.
    child = subprocess.Popen(["/usr/bin/time", "-f", "%M", "-o", f"{work}/peak", *argv], stdout=stdout, stderr=subprocess.PIPE, cwd=cwd)
    error = child.stderr.read()
    _, status, used = os.wait4(child.pid, 0)
    wall = time.perf_counter() - start
    child.returncode = os.waitstatus_to_exitcode(status)
    return {"wall": round(wall, 4), "user": round(used.ru_utime, 4), "sys": round(used.ru_stime, 4),
            "rss_kb": int(open(f"{work}/peak").read().split()[-1]), "exit": child.returncode}, error.decode(errors="replace")


report = {"rounds": rounds, "programs": {}}
for name, inputs in programs.items():
    entry = report["programs"][name] = {"build": {}, "size": {}, "stripped": {}, "sha256": {}, "runs": {}}
    for tool, argv in commands(name, "").items():
        out = f"{work}/{name}.{tool}"
        argv = commands(name, out)[tool]
        result, error = run(argv, subprocess.DEVNULL, cwd=package)
        assert result["exit"] == 0, (tool, name, error)
        entry["build"][tool] = result
        os.chmod(out, 0o755)
        entry["size"][tool] = os.path.getsize(out)
        subprocess.run(["strip", "-o", out + ".stripped", out], check=False, stderr=subprocess.DEVNULL)
        entry["stripped"][tool] = os.path.getsize(out + ".stripped") if os.path.exists(out + ".stripped") else None
        with open(out + ".txt", "wb") as f:
            result, error = run([out, *[f"{work}/{i}" for i in inputs]], f)
        assert result["exit"] == 0, (tool, name, error)
        entry["sha256"][tool] = hashlib.sha256(open(out + ".txt", "rb").read()).hexdigest()
    assert len(set(entry["sha256"].values())) == 1, (name, entry["sha256"])
    print(name, "same output:", entry["sha256"]["rust"][:16], flush=True)

for name, inputs in programs.items():
    entry = report["programs"][name]
    tools = list(entry["size"])
    for tool in tools:
        entry["runs"][tool] = []
    for turn in range(rounds):
        order = tools[turn % len(tools):] + tools[:turn % len(tools)]
        for tool in order:
            with open(f"{work}/{name}.now", "wb") as f:
                result, error = run([f"{work}/{name}.{tool}", *[f"{work}/{i}" for i in inputs]], f)
            assert result["exit"] == 0, (tool, name, error)
            now = hashlib.sha256(open(f"{work}/{name}.now", "rb").read()).hexdigest()
            assert now == entry["sha256"][tool]
            entry["runs"][tool].append(result)
    entry["median"] = {}
    for tool in tools:
        cpu = [r["user"] + r["sys"] for r in entry["runs"][tool]]
        wall = [r["wall"] for r in entry["runs"][tool]]
        entry["median"][tool] = {
            "cpu": round(statistics.median(cpu), 4), "cpu_low": round(min(cpu), 4), "cpu_high": round(max(cpu), 4),
            "wall": round(statistics.median(wall), 4), "wall_low": min(wall), "wall_high": max(wall),
            "rss_kb": statistics.median(r["rss_kb"] for r in entry["runs"][tool])}
        m = entry["median"][tool]
        print(f"{name:9} {tool:13} cpu {m['cpu']:.3f} ({m['cpu_low']:.3f} to {m['cpu_high']:.3f}) wall {m['wall']:.3f} "
              f"memory {m['rss_kb'] / 1024:.1f} MB, file {entry['size'][tool] / 1024:.0f} KB, stripped {(entry['stripped'][tool] or 0) / 1024:.0f} KB", flush=True)
    output.write_text(json.dumps(report, indent=1))
