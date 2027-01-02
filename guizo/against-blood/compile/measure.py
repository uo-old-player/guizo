#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Times a check and a build, from nothing and after a change of one line, for a small and a large program.

usage: measure.py SOURCES WORK OUTPUT.json [ROUNDS] [ROUNDS_OF_GUIZO_CHECK]
"From nothing" gives each compiler an empty home, so it finds none of its caches. What it ships with stays.
"""
import json, os, pathlib, re, shutil, statistics, subprocess, sys, time

sources, work, output = (pathlib.Path(p).resolve() for p in sys.argv[1:4])
rounds = int(sys.argv[4]) if len(sys.argv) > 4 else 10
proof_rounds = int(sys.argv[5]) if len(sys.argv) > 5 else 3
COUNT = 420


def large(language, changed):
    """About 5,000 lines: 420 small functions, and a main that calls all of them."""
    rust = language == "rust"
    lines = [] if rust else ["namespace speed.program", ""]
    let, end = ("let mut", ";") if rust else ("let", "")
    for i in range(COUNT):
        k = 1_000_003 + 2 * i + (1000 if changed and i == COUNT // 2 else 0)
        lines += [
            f"{'fn' if rust else 'priv fn'} step_{i}(x: u64, y: u64) -> u64 {{",
            f"    {let} a: u64 = x.wrapping_mul({k}).wrapping_add(y){end}",
            f"    {let} i: u64 = 0{end}",
            f"    while i < {3 + i % 5} {{",
            f"        if a % {2 + i % 7} == 0 {{",
            f"            a = a.wrapping_add(i){end}",
            "        } else {",
            f"            a = a ^ (a >> {1 + i % 9}){end}",
            "        }",
            f"        i += 1{end}",
            "    }",
            "    a",
            "}",
        ][:13]
    lines += ["fn main() {" if rust else "pub fn main() needs { std.sys.Stdio } fails { std.sys.IoError } {", f"    {let} a: u64 = 1{end}"]
    lines += [f"    a = step_{i}(a, {i}){end}" for i in range(COUNT)]
    lines += ['    println!("{}", a);' if rust else '    std.sys.Stdio.write_out("$a\\n")?', "}"]
    return "\n".join(lines) + "\n"


def small(language, changed):
    """The program fannkuch, and for the change a sum that starts with a one."""
    text = (sources / ("speed/rs/fannkuch.rs" if language == "rust" else "speed/blood/fannkuch.blood")).read_text()
    text = text.replace("speed.fannkuch", "speed.program")
    if changed:
        new = re.sub(r"(let (?:mut )?checksum(?:: i64)? = 0)", lambda m: m.group(1)[:-1] + "1", text)
        assert new != text
        return new
    return text


def steps(tool, here):
    rs, out = str(here / "program.rs"), str(here / "program.out")
    rustc = ["rustc", "--edition", "2024", "-C", f"incremental={here}/incremental"]
    return {
        "rust": {"check": [*rustc, "--emit=metadata", "-o", out + ".rmeta", rs], "build": [*rustc, "-O", "-o", out, rs], "build-dev": [*rustc, "-o", out, rs]},
        "blood": {"check": ["blood", "check"], "build": ["blood", "build", "speed.program.main", "--release", "-o", out],
                  "build-dev": ["blood", "build", "speed.program.main", "--dev", "-o", out]},
        "guizo": {"check": ["guizo", "check", rs], "build": ["guizo", "build", "--release", "-o", out, rs], "build-dev": ["guizo", "build", "-o", out, rs]},
    }[tool]


def run(argv, here):
    environment = {**os.environ, "HOME": str(here / "home"), "XDG_CACHE_HOME": str(here / "home/cache")}
    start = time.perf_counter()
    done = subprocess.run(["/usr/bin/time", "-f", "%U %S %M", "-o", str(here / "time"), *argv], cwd=here / "package", env=environment,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=900)
    wall = time.perf_counter() - start
    assert done.returncode == 0, (argv, done.stdout.decode(errors="replace")[-1500:])
    user, system, peak = (here / "time").read_text().split()[-3:]
    return {"wall": round(wall, 3), "cpu": round(float(user) + float(system), 3), "rss_kb": int(peak)}


def place(here, make, changed):
    (here / "program.rs").write_text(make("rust", changed))
    (here / "package/program.blood").write_text(make("blood", changed))


report = {"rounds": rounds, "rounds_of_guizo_check": proof_rounds, "lines": {}, "runs": {}, "median": {}}
for size, make in (("small", small), ("large", large)):
    report["lines"][size] = {l: make(l, False).count("\n") for l in ("rust", "blood")}
    print(size, report["lines"][size], flush=True)
    for turn in range(rounds):
        tools = ["rust", "blood", "guizo"]
        for tool in tools[turn % 3:] + tools[:turn % 3]:
            for step in ("build", "build-dev", "check"):
                if tool == "guizo" and step == "check" and turn >= proof_rounds:
                    continue
                here = work / f"{size}-{tool}-{step}"
                shutil.rmtree(here, ignore_errors=True)
                (here / "package").mkdir(parents=True)
                (here / "home").mkdir()
                (here / "package/package.blood").write_text('Package { name: "speed", version: "0.1.0" }\n')
                place(here, make, False)
                argv = steps(tool, here)[step]
                for state in ("from-nothing", "after-one-line"):
                    if state == "after-one-line":
                        place(here, make, True)
                    report["runs"].setdefault(f"{size} {step} {state} {tool}", []).append(run(argv, here))
    for key, runs in report["runs"].items():
        if key.startswith(size):
            walls = [r["wall"] for r in runs]
            m = report["median"][key] = {"wall": round(statistics.median(walls), 3), "low": min(walls), "high": max(walls),
                                         "cpu": round(statistics.median(r["cpu"] for r in runs), 3), "rss_kb": statistics.median(r["rss_kb"] for r in runs), "rounds": len(runs)}
            print(f"{key:44} wall {m['wall']:.2f} ({m['low']:.2f} to {m['high']:.2f}) cpu {m['cpu']:.2f} memory {m['rss_kb'] / 1024:.0f} MB, {m['rounds']} rounds", flush=True)
    output.write_text(json.dumps(report, indent=1))
