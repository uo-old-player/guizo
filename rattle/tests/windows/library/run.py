# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0

"""run.py FOLDER [WINE]: runs the programs that build.sh wrote to FOLDER and compares what they print and their exit status.
On Linux give the program `wine`; the ones with a window need a display then, and `xvfb-run -a python3 run.py FOLDER wine` gives
them one. On Windows they need a session that has a desktop."""
import os, subprocess, sys, tempfile

folder, wine = os.path.abspath(sys.argv[1]), sys.argv[2:]
CALL = """pow true 81
sorted true
-7 -6 -5 -4 -3 -2 -1 0 1 2 3 4 5 6
true FIȘĂ \U0001d11e
no library true 126
no function true 127
a zero in a name true
"""
QUEUE = """in order 5000 paints 1
ticks 3 few turns true
kept open true
destroyed true
"""
COMMAND = """arguments true
both streams 409600 409600 true
copy TO THE CHILD
exit Some(0) true
exit Some(3) false
exit Some(200) false
COMMAND_SET Some("by the parent")
COMMAND_GIVEN None
COMMAND_REMOVED Some("yes")
COMMAND_SET Some("by the parent")
COMMAND_GIVEN Some("value 7")
COMMAND_REMOVED None
in the folder
true <into a file>
still running true
killed true in time true
kill after the end true
missing Some(NotFound)
"""
# The name, the arguments, the exit status, and the output or a check of it.
PROGRAMS = [
    ("call", [], 0, CALL.__eq__),
    ("queue", [], 0, QUEUE.__eq__),
    ("command", [], 0, COMMAND.__eq__),
    ("hello_gui", ["--auto"], 0, "button 1\n".__eq__),
    ("clicks", ["--auto"], 3, "".__eq__),
    ("everyday", ["two words", "c\u0103su\u021b\u0103"], 0, lambda out: out.count("ok ") == 17 and "FAIL" not in out),
    ("soak", ["10"], 0, lambda out: out.endswith(" 0 failures\n")),
]
failed = 0
for name, arguments, status, good in PROGRAMS:
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as scratch:
        try:
            done = subprocess.run(wine + [os.path.join(folder, name + ".exe")] + arguments, cwd=scratch, stdin=subprocess.DEVNULL,
                                  capture_output=True, timeout=180, env=dict(os.environ, RATTLE_TEST="value 7"))
        except subprocess.TimeoutExpired as late:
            print(f"FAIL {name}: no end after 180 s\n{(late.stdout or b'').decode('utf-8', 'replace')}")
            failed += 1
            continue
    out = done.stdout.decode("utf-8", "replace")
    if done.returncode == status and good(out):
        print(f"ok   {name}", *([out.strip()] if name == "soak" else []))
    else:
        failed += 1
        print(f"FAIL {name}: exit {done.returncode}, wanted {status}\n{out}{done.stderr.decode('utf-8', 'replace')}")
sys.exit(1 if failed else 0)
