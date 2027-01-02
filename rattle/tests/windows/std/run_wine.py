# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0

"""run_wine.py FOLDER [KEY,KEY...]: what run.ps1 does, under Wine on Linux, for a machine that has no Windows. It runs each exe of
FOLDER/exe and prints the lines of run.ps1, which compare.py reads: `RESULT KEY EXIT MILLISECONDS STDOUT STDERR`.

Wine is not Windows, so a program that passes here can still fail there, and the other way round. Two things differ from run.ps1:

- Linux gives the parent only the low 8 bits of the exit code of a process. The two exception codes that a program of the tests ends
  with (0xC000001D, a panic, and 0x80000003, an overflow) are 29 and 3 then. They get their 32 bits back only for a program whose
  test asks for that very end (132 or 133 in the manifest), so another program that ends with 29 or 3 is still told as such.
- `ulimit -v` of a test is not set, since Wine itself needs more.

The prefix is WINEPREFIX, or a new one below FOLDER. JOBS (4) programs run at once.
"""
import base64, concurrent.futures, json, os, shutil, subprocess, sys, tempfile, time

folder = os.path.abspath(sys.argv[1])
only = set(sys.argv[2].split(",")) if len(sys.argv) > 2 else None
environment = dict(os.environ, WINEDEBUG=os.environ.get("WINEDEBUG", "-all"), WINEDLLOVERRIDES="mscoree=;mshtml=")
environment.setdefault("WINEPREFIX", os.path.join(folder, "wine"))
wine = os.environ.get("WINE") or shutil.which("wine64") or "/usr/lib/wine/wine64"
CODES = {(132, 0x1D): 0xC000001D - (1 << 32), (133, 0x03): 0x80000003 - (1 << 32)}


def windows_path(path):
    return "Z:" + path.replace("/", "\\")


def run(program):
    key = program["key"]
    exe = os.path.join(folder, "exe", key + ".exe")
    with tempfile.TemporaryDirectory(prefix="wine-", ignore_cleanup_errors=True) as root:
        scratch = os.path.join(root, key)
        os.mkdir(scratch)
        given = program.get("arguments")
        arguments = given if given is not None else [windows_path(scratch)]
        name = program.get("input_file")
        source = open(os.path.join(folder, name.replace("\\", "/")), "rb") if name else subprocess.DEVNULL
        started = time.time()
        with open(os.path.join(root, "out"), "w+b") as out, open(os.path.join(root, "err"), "w+b") as err:
            process = subprocess.Popen([wine, exe] + arguments, stdin=source, stdout=out, stderr=err, cwd=os.path.join(folder, "cwd"),
                                       env=dict(environment, **(program.get("variables") or {})))
            try:
                code = process.wait(timeout=60)
                code = str(CODES.get((program["status"], code), code))
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
                code = "TIMEOUT"
            milliseconds = int((time.time() - started) * 1000)
            out.seek(0)
            err.seek(0)
            texts = [base64.b64encode(stream.read()).decode() for stream in (out, err)]
    return f"RESULT {key} {code} {milliseconds} {texts[0]} {texts[1]}"


programs = [p for p in json.load(open(os.path.join(folder, "manifest.json"), encoding="utf-8"))
            if (only is None or p["key"] in only) and os.path.isfile(os.path.join(folder, "exe", p["key"] + ".exe"))]
os.makedirs(environment["WINEPREFIX"], exist_ok=True)
os.makedirs(os.path.join(folder, "cwd"), exist_ok=True)
# Makes the prefix, and waits until it is there: programs that start while another one makes it can fail.
subprocess.run([wine, "wineboot", "--init"], env=environment, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
               timeout=300)
with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:
    for line in pool.map(run, programs):
        print(line, flush=True)
