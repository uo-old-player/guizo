# Copyright 2026 Open Rattle contributors
# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0
# Modified by the Guizo project: taken from ../windows/programs/build.py (`output_of` and `run_in`), to run on another machine
# than the one that built.

"""run.py FOLDER [KEY,KEY...]: runs, on Linux on ARM64, the programs that `../windows/programs/build.py --arm64` wrote to FOLDER, as
`program_test` runs them, and prints the lines that ../windows/std/compare.py reads: `RESULT KEY EXIT MILLISECONDS STDOUT STDERR`.

EXIT is what a shell would say: a program that a signal ended has 128 and the number of the signal. JOBS (4) programs run at once.
EMULATOR is the program that runs them on another machine, for example `qemu-aarch64`.
"""
import base64, concurrent.futures, json, os, resource, shlex, signal as signals, subprocess as sp, sys, tempfile, time

folder = os.path.abspath(sys.argv[1])
only = set(sys.argv[2].split(",")) if len(sys.argv) > 2 else None
emulator = shlex.split(os.environ.get("EMULATOR", ""))


def output_of(words, signal, **options):
    """The status, output and errors of a program. One with a `signal` is sent that once it has printed something."""
    # A file, as in Bazel's test: `buffer_lists/offsets` writes at offsets, which a pipe refuses.
    with tempfile.TemporaryFile() as stdout, tempfile.TemporaryFile() as stderr:
        program = sp.Popen(words, stdout=stdout, stderr=stderr, **options)
        try:
            end = time.time() + 60
            if signal:
                while program.poll() is None and not os.fstat(stdout.fileno()).st_size and time.time() < end:
                    time.sleep(0.01)
                program.send_signal(getattr(signals, "SIG" + signal))
            code = program.wait(timeout=max(1, end - time.time()))
        finally:
            program.kill()
        stdout.seek(0)
        stderr.seek(0)
        return code, stdout.read(), stderr.read()


def run(program):
    with tempfile.TemporaryDirectory(prefix="arm64-", ignore_cleanup_errors=True) as scratch:
        name = program.get("input_file")
        stdin = open(os.path.join(folder, name.replace("\\", "/")), "rb") if name else sp.DEVNULL
        shell = "".join(f"ulimit {limit} || exit 99; " for limit in program["ulimits"]) + 'exec "$0" "$@"'
        arguments = program["arguments"] if program["arguments"] is not None else [scratch]
        started = time.time()
        try:
            code, stdout, stderr = output_of(["sh", "-c", shell, *emulator, os.path.join(folder, "exe", program["key"] + ".arm64"), *arguments],
                                             program["signal"], stdin=stdin, cwd=scratch, env=dict(os.environ, **program["variables"]))
            code = str(code if code >= 0 else 128 - code)
        except sp.TimeoutExpired:
            code, stdout, stderr = "TIMEOUT", b"", b""
        milliseconds = int((time.time() - started) * 1000)
    return f"RESULT {program['key']} {code} {milliseconds} {base64.b64encode(stdout).decode()} {base64.b64encode(stderr).decode()}"


# As in build.py: some programs end by a signal on purpose, and a core dump of one can take minutes.
hard = resource.getrlimit(resource.RLIMIT_CORE)[1]
resource.setrlimit(resource.RLIMIT_CORE, (hard and 1, hard))
programs = [p for p in json.load(open(os.path.join(folder, "manifest.json"), encoding="utf-8"))
            if (only is None or p["key"] in only) and os.path.isfile(os.path.join(folder, "exe", p["key"] + ".arm64"))]
with concurrent.futures.ThreadPoolExecutor(int(os.environ.get("JOBS", "4"))) as pool:
    for line in pool.map(run, programs):
        print(line, flush=True)
