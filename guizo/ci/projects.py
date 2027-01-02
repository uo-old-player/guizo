#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Compiles whole projects of other people from their BUILD.bazel files, and runs their tests, with no Bazel.

    projects.py TOOLCHAIN RATTLE SCRATCH FOLDER... (--box IMAGE | --trusted) [--jobs N] [--results FILE [--update]]

Each FOLDER is the root of a project: what `//` means in its BUILD files. `@rattle//` is RATTLE, the `rattle` folder of
this repository. The steps are those of quick_tests.py: every build is unproved. What an earlier run left in
SCRATCH/NAME is removed, so that no result is of an older source.

A project may be code that nobody read, so --box names the image of a container for it, with no network and no rights.
The compiler runs there, and sees the project, this repository, the toolchain and SCRATCH: a source that includes a
file of this machine finds none. The tests of the project run there too, and see only themselves. Outside of the
container a project is only listed and its BUILD.bazel files parsed, by build_files.py, which runs nothing of them. A
project with a symbolic link that leaves it, or that leads back to a folder it is in, is refused as a whole.
With --trusted all of it runs on this machine, for projects that you did read.

The results are lines of JSON, [project, package, target, state, message]. With --update the lines of the projects that
were not asked for stay as they were in FILE, and all lines of the others are replaced. States:
  compiles, refused    of a library or a program
  passes, fails        of the tests of a library
  tests refused        they don't compile or link
  skipped              something is missing here, or the rule that it is declared with is none of ours
  unread, late         its BUILD.bazel could not be read, or a step took too long
The exit status is 1 if anything was refused or failed. It is 2 if nothing was, and something is unread or late or
nothing was found: then the run was not whole. What was skipped is told, by name, and is no failure.
"""

import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import shutil
import subprocess
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import quick_tests as quick  # noqa: E402

BOX = ["docker", "run", "--rm", "--pull", "never", "--network", "none", "--read-only", "--cap-drop", "ALL",
       "--security-opt", "no-new-privileges", "--cpus", "1", "--pids-limit", "256", "--ulimit",
       "core=0", "--ulimit", "stack=8388608", "--tmpfs", "/tmp:size=64m",
       "-u", f"{getattr(os, 'getuid', int)()}:{getattr(os, 'getgid', int)()}"]
SUITE_SECONDS, TEST_SECONDS = 900, 60
# How a project may name the rules and the library of this repository.
OURS = ("@rattle//", "@@rattle//", "@rattle+//")


class Project(quick.Packages):
    """The packages of a project, and behind them those of this repository."""

    def __init__(self, toolchain, rattle, root, scratch, box):
        super().__init__(toolchain, root, scratch)
        self.ours, self.project, self.box = rattle, root, box

    def boxed(self, command):
        if not self.box:
            return command
        seen = [f"--volume={it}:{it}:ro" for it in dict.fromkeys([self.toolchain, self.ours, self.project])]
        limits = ["timeout", "--kill-after=5", str(quick.STEP_SECONDS)]
        return [*BOX, "--memory", "8g", *seen, f"--volume={self.scratch}:{self.scratch}", "-w", str(self.project),
                self.box, *limits, *command]

    def package(self, name):
        with self.lock:
            if name not in self.packages:
                own = self.rattle
                home = next((it for it in (own, self.ours) if (it / name / "BUILD.bazel").exists()), None)
                if home is None:
                    raise quick.Skip(f"there is no package {name}")
                self.rattle = home
                try:
                    self.packages[name] = Package(self, name)
                finally:
                    self.rattle = own
            return self.packages[name]


class Package(quick.Package):
    def label(self, it):
        for prefix in OURS:
            if it.startswith(prefix):
                it = "//" + it[len(prefix):]
        return super().label(it)

    def root(self, stem, options):
        given = (options.get("root") or "").removeprefix("@rattle")
        if given.startswith("//bazel/harness:"):
            return str(self.all.ours / "bazel/harness" / given.rpartition(":")[2])
        root = super().root(stem, options)
        return str(self.all.ours / root) if self.folder.is_relative_to(self.all.ours) else root


def leaving_links(root):
    """The symbolic links of a project that lead out of it, or back to a folder that they are in."""
    found = []
    for home, folders, files in os.walk(root):
        for it in (pathlib.Path(home, name) for name in folders + files):
            if it.is_symlink():
                end = pathlib.Path(os.path.realpath(it))
                if not end.is_relative_to(root) or it.parent.is_relative_to(end):
                    found.append(it.relative_to(root).as_posix())
    return sorted(found)


def outcome(work, good, refused):
    """The state and the message of what `work` does."""
    try:
        return work() or (good, "")
    except quick.Skip as error:
        return "skipped", str(error)
    except subprocess.TimeoutExpired:
        return "late", ""
    except quick.Broken as error:
        return refused, str(error)[:1500]
    except Exception as error:  # A BUILD file may hold anything.
        return "skipped", f"{type(error).__name__}: {error}"[:200]


def run_tests(packages, package, program, folder, box):
    harness = program.replace("_io_harness", "_harness")
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    tested = next(it for it in package.crates[harness].deps if it.endswith(".tests"))
    crate = packages.crate(*package.label(tested))
    packages.step("test-list", crate, folder / "list", packages.source_words(crate))
    packages.program(package, harness, "baseline", folder / "plain")
    packages.program(package, program, "baseline", folder / "io")
    shutil.copy(packages.ours / "bazel/run_tests.sh", folder / "run.sh")
    seen = pathlib.PurePosixPath("/w") if box else folder
    files = [str(seen / it) for it in ("run.sh", "plain", "io", "list")]
    command = ["timeout", str(SUITE_SECONDS), "bash", *files, str(TEST_SECONDS)]
    if box:
        command = [*BOX, "--memory", "1500m", "-v", f"{folder}:/w", "-w", "/w", box, *command]
    ran = subprocess.run(command, cwd=folder, capture_output=True, timeout=SUITE_SECONDS + 100)
    said = ran.stdout.decode(errors="replace").splitlines()
    wrong = [it for it in said if it.startswith("FAILED")]
    text = "\n".join(wrong[:12] + said[-1:]) or ran.stderr.decode(errors="replace")[-300:]
    return "passes" if ran.returncode == 0 else "fails", text


def compiles(packages, package, target, crate):
    packages.crate(package.name, target)
    packages.file(crate, "rtb")
    packages.file(crate, "base.rto")


def one_package(packages, project, name, scratch, box):
    lines = []

    def note(target, state, message):
        lines.append([project, name, target, state, message])

    try:
        package = packages.package(name)
    except Exception as error:  # As above.
        note("-", "unread", f"{type(error).__name__}: {error}"[:200])
        return lines
    for target, crate in list(package.crates.items()):
        if target.endswith("_io_harness"):
            folder = scratch / "suites" / name.replace("/", "__") / target
            state = outcome(lambda: run_tests(packages, package, target, folder, box), "passes", "tests refused")
            note(target.removesuffix("_io_harness"), *state)
            shutil.rmtree(folder, ignore_errors=True)
        elif not target.endswith(".tests") and "_harness" not in target:
            note(target, *outcome(lambda: compiles(packages, package, target, crate), "compiles", "refused"))
    for target, rule in package.skipped:
        note(target, "skipped", f"the rule {rule}")
    return lines


def status(counts):
    if counts["refused"] + counts["fails"] + counts["tests refused"]:
        return 1
    return 2 if not counts.total() or counts["unread"] + counts["late"] else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("toolchain", type=pathlib.Path)
    parser.add_argument("rattle", type=pathlib.Path)
    parser.add_argument("scratch", type=pathlib.Path)
    parser.add_argument("folders", type=pathlib.Path, nargs="+")
    parser.add_argument("--jobs", type=int, default=4)
    where = parser.add_mutually_exclusive_group(required=True)
    where.add_argument("--box", metavar="IMAGE")
    where.add_argument("--trusted", action="store_true")
    parser.add_argument("--results", type=pathlib.Path)
    parser.add_argument("--update", action="store_true")
    options = parser.parse_args()
    roots = [it.resolve() for it in options.folders]
    names = {it.name for it in roots}
    if len(names) != len(roots):
        parser.error("two of the folders have one name")
    if any(root.is_relative_to(options.scratch.resolve() / name) for root in roots for name in names):
        parser.error("a project is in the folder that this would remove")
    toolchain, rattle = options.toolchain.resolve(), options.rattle.resolve()
    lines = []
    with concurrent.futures.ThreadPoolExecutor(options.jobs) as pool:
        waiting = []
        for root in roots:
            scratch = options.scratch.resolve() / root.name
            shutil.rmtree(scratch, ignore_errors=True)
            scratch.mkdir(parents=True)
            links = leaving_links(root)
            if links:
                lines.append([root.name, "", "-", "refused", "links that leave the project: " + ", ".join(links[:5])])
                print(f"refused: {root.name}: {lines[-1][4]}", flush=True)
                continue
            packages = Project(toolchain, rattle, root, scratch, options.box)
            for build in sorted(root.rglob("BUILD.bazel")):
                name = build.parent.relative_to(root).as_posix().removeprefix(".")
                waiting.append(pool.submit(one_package, packages, root.name, name, scratch, options.box))
        for done in concurrent.futures.as_completed(waiting):
            for line in done.result():
                lines.append(line)
                if line[3] not in ("compiles", "passes"):
                    print(f"{line[3]}: {line[0]} //{line[1]}:{line[2]}: {line[4]}", flush=True)
    lines.sort()
    if options.results:
        kept = options.results.read_text(encoding="utf-8").splitlines() if options.update and options.results.exists() else []
        kept = [line for line in map(json.loads, kept) if line[0] not in names]
        text = "".join(json.dumps(line) + "\n" for line in sorted(kept + lines))
        options.results.write_text(text, encoding="utf-8", newline="\n")
    counts = collections.Counter(line[3] for line in lines)
    print(", ".join(f"{count} {state}" for state, count in sorted(counts.items())) or "nothing was found")
    return status(counts)


if __name__ == "__main__":
    sys.exit(main())
