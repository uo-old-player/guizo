#!/usr/bin/env python3
"""Runs the compiler's tests with a compiler that is already built, and with no Bazel and no proofs.

    quick_tests.py TOOLCHAIN RATTLE SCRATCH [--jobs N] [--list] [PACKAGE...]

TOOLCHAIN is an unpacked toolchain, RATTLE is the `rattle` folder of this repository, and SCRATCH is a folder
that this may fill and that keeps the libraries between runs. A PACKAGE is a folder of RATTLE, like tests/dialect,
and stands for all the packages below it.

This reads the BUILD.bazel files and takes the same steps as bazel/rules.bzl for an unproved build. So it needs little
memory, and an answer comes in minutes. It is no substitute for the tests in Bazel: nothing here is proved, and
a test of a proof, or one that needs a C compiler or a processor's special units, is counted as skipped.

The exit status is 1 if a test failed. It is 2 if none did and the run was not whole: a BUILD.bazel could not be read,
or nothing that was asked for is there.
"""

import argparse
import collections
import concurrent.futures
import glob as globs
import os
import pathlib
import re
import shutil
import subprocess
import sys
import threading
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from build_files import Anything, Reader, Refused  # noqa: E402

PANICKED, OVERFLOWED = 132, 133
STEP_SECONDS, TEST_SECONDS = 600, 120
READY = ["core", "os", "access", "heap", "global", "alloc", "std"]


class Skip(Exception):
    """This test needs something that is not here."""


class Broken(Exception):
    """A step failed."""


Crate = collections.namedtuple("Crate", "package name root deps options")
Test = collections.namedtuple("Test", "label run")


def inside_path(path):
    """The path, if it can't leave the folder that it starts from: what is written here is named by such paths."""
    if pathlib.PurePosixPath(path).is_absolute() or ".." in pathlib.PurePosixPath(path).parts:
        raise Refused(f"the path {path!r} may leave its folder")
    return path


class Package:
    """One BUILD.bazel, which is read and never run: build_files.py says how."""

    def __init__(self, all_packages, name):
        self.all, self.name, self.folder = all_packages, name, all_packages.rattle / name
        self.crates, self.tests, self.skipped, self.aliases = {}, [], [], {}
        rules = {
            "alias": self.alias,
            "errors_test": self.errors_test,
            "glob": self.glob,
            "joined_test": lambda name, **_: self.skipped.append((name, "a foreign image")),
            "load": self.load,
            "printing_test": self.printing_test,
            "program_test": self.program_test,
            "rattle_binary": self.binary,
            "rattle_library": self.library,
            "rattle_test": self.crate_test,
            "select": lambda choices, **_: choices.get("//conditions:default", []),
            "unit_tests": self.unit_tests,
            "Label": lambda it: it,
            "PANICKED": PANICKED,
            "OVERFLOWED": OVERFLOWED,
        }
        self.rules = rules
        self.names = dict(rules)
        file = self.folder / "BUILD.bazel"
        Reader(self.names).read(file.read_text(encoding="utf-8"), str(file))

    def load(self, file, *names, **renamed):
        for new, old in [(it, it) for it in names] + list(renamed.items()):
            # A rule of the package itself has the name of one of ours, and does something else.
            theirs = file.startswith(":") or file.endswith("/tests:defs.bzl") and not file.endswith("//tests:defs.bzl")
            known = None if theirs else self.rules.get(old)
            self.names[new] = known or (Anything() if old.isupper() else self.stub(old))

    def stub(self, rule):
        def declare(*_, name=None, **__):
            if name and rule.endswith("_test"):
                self.skipped.append((name, rule))
            return Anything()

        return declare

    def glob(self, include, exclude=(), **_):
        for pattern in [*include, *exclude]:
            inside_path(pattern)

        def find(patterns):
            return {
                pathlib.Path(it).as_posix()
                for pattern in patterns
                for it in globs.glob(pattern, root_dir=self.folder, recursive=True)
                if (self.folder / it).is_file() and not self.below_another(it)
            }

        return sorted(find(include) - find(exclude))

    def below_another(self, path):
        return any((self.folder / it / "BUILD.bazel").exists() for it in list(pathlib.Path(path).parents)[:-1])

    def root(self, stem, options):
        given = options.get("root")
        if given:
            inside_path(given.lstrip("/"))
            package, _, file = given.removeprefix("//").rpartition(":")
            return f"{package}/{file}" if given.startswith("//") else self.inside(given.removeprefix(":"))
        found = [f"{stem}{end}" for end in (".rt", ".rs") if (self.folder / f"{stem}{end}").exists()]
        return self.inside((found or [stem + ".rt"])[0])

    def inside(self, file):
        return f"{self.name}/{file}" if self.name else file

    def label(self, it):
        if it.startswith("@"):
            raise Skip("another repository")
        if not it.startswith("//"):
            return self.name, it.removeprefix(":")
        package, _, name = it[2:].partition(":")
        return package, name or package.rpartition("/")[2]

    def declare(self, name, stem, deps, options, test_deps=()):
        if not re.fullmatch(r"\w[\w.+-]*", name):
            raise Refused(f"{name!r} is no name of a crate")
        root = self.root(stem, options)
        self.crates[name] = Crate(self.name, name, root, list(deps), options)
        with_tests = options | {"keeps_tests": True}
        self.crates[name + ".tests"] = Crate(self.name, name + ".tests", root, list(deps) + list(test_deps), with_tests)

    def library(self, name, deps=(), uses_core=True, test_deps=(), **options):
        self.declare(name, "src/lib", (["//library/core"] if uses_core else []) + list(deps), options, test_deps)

    def alias(self, name, actual, **_):
        self.aliases[name] = actual

    def binary(self, name, deps=(), test_deps=(), **options):
        self.declare(name, "src/main", ["//library/core"] + list(deps), options, test_deps)

    def test(self, name, run):
        self.tests.append(Test(f"//{self.name}:{name}", run))

    def program_test(self, name, status=0, input=None, output=None, interpret=True, optimize_too=False, loopback=False,
                     ulimits=("-s 8192",), arguments=(), variables=None, signal=None, **options):
        self.binary(name, **options)
        if "manual" in options.get("tags", []) and not self.all.manual:
            self.skipped.append((name, "a tag that says manual"))
            return
        if loopback or options.get("processor"):
            self.skipped.append((name, "a network or a processor of its own"))
            return
        kinds = [(name, "dev")]
        if options.get("o3"):
            kinds = [(name, "whole" if options.get("whole_program") else "o3")]
        elif options.get("baseline"):
            kinds = [(name, "baseline")]
        else:
            kinds.append((name + ".baseline", "baseline"))
        if optimize_too:
            kinds += [(name + ".o3", "whole"), (name + ".o3_crates", "o3")]
        for title, kind in kinds:
            self.test(title + "_test", lambda work, kind=kind: self.all.run_program(
                self, name, kind, work, status, input, output, ulimits, arguments, variables or {}, signal))
        if interpret and not input:
            self.test(name + "_interpreter_test", lambda work: self.all.interpret(self, name, work, status, output))

    def errors_test(self, name, src, expected, deps=(), const_eval=True, **_):
        self.test(name, lambda work: self.all.check_errors(self, work, src, expected, deps, const_eval))

    def printing_test(self, name, arguments=(), in_source=False, **options):
        self.binary(name, **options)
        compare = self.all.rattle / "compiler/test-harness/compare.sh"
        words = [self.folder / "stdout", "in-source" if in_source else "here", *arguments]
        self.test(name + "_test", lambda work: self.all.run_script(compare, self, [name], words, work))

    def unit_tests(self, name, deps, **options):
        self.library(name, deps=deps, **options)
        self.binary(name + "_main", deps=list(deps) + [name, "//compiler/test-harness:test_harness"], **options)
        script = self.all.rattle / "compiler/test-harness/run.sh"
        self.test(name + "_test", lambda work: self.all.run_script(script, self, [name + "_main"], [], work))

    def crate_test(self, name, crate, **options):
        for key in ["args", "flaky", "size", "timeout"]:
            options.pop(key, None)
        package, below = self.label(crate)
        tests = f"//{package}:{below}.tests"
        harnesses = []
        for suffix, root in [("harness", "plain"), ("io_harness", "with_io")]:
            harness = f"{name.replace('.', '_')}_{suffix}"
            self.binary(harness, deps=[tests, "//library/std"], **(options | {"root": f"//bazel/harness:{root}.rt"}))
            harnesses.append(harness)
        self.test(name, lambda work: self.all.run_crate_tests(self, harnesses, tests, work))


class Packages:
    def __init__(self, toolchain, rattle, scratch):
        self.toolchain, self.rattle, self.scratch = toolchain, rattle, scratch
        self.compiler, self.accept = toolchain / "bin/rattle", False
        self.manual = False
        self.ready = toolchain / "toolchain/root/bazel-out/k8-fastbuild/bin/library"
        self.packages, self.made, self.lock = {}, {}, threading.RLock()

    def package(self, name):
        with self.lock:
            if name not in self.packages:
                inside_path(name)
                if not (self.rattle / name / "BUILD.bazel").exists():
                    raise Skip(f"there is no package {name}")
                self.packages[name] = Package(self, name)
            return self.packages[name]

    def crate(self, package, name):
        home = self.package(package)
        if name in home.aliases:
            return self.crate(*home.label(home.aliases[name]))
        found = home.crates.get(name)
        if not found:
            raise Skip(f"//{package}:{name} is no crate of ours")
        if found.options.get("cc_deps") or found.options.get("rust_deps"):
            raise Skip("foreign code")
        return found

    def deps(self, crate):
        package = self.package(crate.package)
        found = []
        for it in crate.deps:
            dep = self.crate(*package.label(it))
            if dep not in found:
                found.append(dep)
        return found

    def below(self, crate):
        """All the crates below this one, each after those below it."""
        found = []

        def visit(it):
            for dep in self.deps(it):
                if dep not in found:
                    visit(dep)
                    found.append(dep)

        visit(crate)
        return found

    def is_library(self, crate):
        name = crate.name.partition(".")[0]
        return crate.package == f"library/{name}"

    def words(self, crate):
        name, options = crate.name.partition(".")[0], crate.options
        words = ["--crate-name", name] + (["--library-crates", name] if self.is_library(crate) else [])
        for feature in options.get("crate_features", []):
            words += ["--feature", f"{name}/{feature}"]
        if not options.get("debug_assertions", True):
            words += ["--no-debug-assertions", name]
        if not options.get("proved", True):
            words += ["--lossy-casts", name]
        if options.get("crate_edition"):
            words += ["--edition", f"{name}/{options['crate_edition']}"]
        for key, value in options.get("crate_env", {}).items():
            words += ["--env", f"{name}/{key}={value}"]
        return words + (["--tests"] if options.get("keeps_tests") else [])

    def boxed(self, command):
        """The command that compiles. projects.py puts it in a container."""
        return command

    def step(self, step, crate, output, words):
        output.parent.mkdir(parents=True, exist_ok=True)
        command = [self.compiler, step, *self.words(crate), "--threads", "1", "--output", output, *words]
        command = self.boxed([str(it) for it in command])
        done = subprocess.run(command, cwd=self.rattle, capture_output=True, timeout=STEP_SECONDS)
        if b"so it needs an `--image`" in done.stderr:
            raise Skip("foreign code")
        if done.returncode:
            raise Broken(f"{step} of //{crate.package}:{crate.name} ended with {done.returncode}\n"
                         + done.stderr.decode(errors="replace")[:3000])

    def file(self, crate, end):
        """A file of a crate that others may need, which is made once."""
        if crate.package.removeprefix("library/") in READY and "." not in crate.name:
            ready = self.ready / crate.name / f"{crate.name}.{'rto' if end == 'base.rto' else end}"
            if ready.exists():
                return ready
        output = self.scratch / "made" / crate.package / f"{crate.name}.{end}"
        with self.lock:
            lock = self.made.setdefault(output, threading.Lock())
        with lock:
            if output.exists():
                return output
            partial = output.with_name("partial-" + output.name)
            self.make(crate, end, partial)
            partial.rename(output)
        return output

    def source_words(self, crate, constants_only=False):
        deps, words = self.deps(crate), []
        for dep in deps:
            words += ["--interface", self.file(dep, "rti")]
        if not constants_only or crate.options.get("const_eval"):
            for dep in deps:
                words += ["--codegen-interface", self.file(dep, "rtc")]
        return words + [crate.root]

    def make(self, crate, end, output):
        if end in ("rti", "rtc"):
            # Both come from one step, and either may be asked for first.
            other = output.with_name(f"unused-{crate.name}.{'rtc' if end == 'rti' else 'rti'}")
            sides = [output, other] if end == "rti" else [other, output]
            self.step("interface", crate, sides[0], ["--codegen-output", sides[1], *self.source_words(crate)])
            other.unlink()
        elif end in ("rtb", "rtg"):
            other = output.with_name(f"unused-{crate.name}.{'rtg' if end == 'rtb' else 'rtb'}")
            sides = [output, other] if end == "rtb" else [other, output]
            self.step("bodies", crate, sides[0], ["--export-output", sides[1], *self.source_words(crate)])
            other.unlink()
        elif end == "rtm":
            self.step("mir", crate, output, self.source_words(crate, constants_only=True))
        elif end == "base.rto":
            if self.is_library(crate) and not crate.options.get("keeps_tests"):
                self.optimize(crate, output, ["-O3"], "rtb")
            else:
                self.step("object", crate, output, ["--baseline", *self.source_words(crate)])
        elif end == "rts":
            if self.is_library(crate) and not crate.options.get("keeps_tests"):
                self.optimize(crate, output, ["-O3"], "rtb")
            else:
                fuel = crate.options.get("fuel")
                self.optimize(crate, output, [] if fuel is None else ["--fuel", fuel], "rtg")
        elif end == "o3.rts":
            self.optimize(crate, output, ["-O3"], "rtb")
        elif end == "whole.rts":
            self.optimize(crate, output, ["-O3", "--whole-program"], "rtb")
        else:
            raise AssertionError(end)

    def optimize(self, crate, output, options, end):
        below = [self.file(it, end) for it in self.below(crate)]
        self.step("object", crate, output, [self.file(crate, "rtb"), *below, *options])

    def program(self, package, name, kind, output):
        crate = self.crate(package.name, name)
        if kind == "whole":
            objects = [self.file(crate, "whole.rts")]
        else:
            end = {"dev": "rts", "baseline": "base.rto", "o3": "o3.rts"}[kind]
            objects = [self.file(it, end) for it in [*self.below(crate), crate]]
        sizes = []
        for option in ["foreign_stack", "stack_size", "table_space"]:
            if crate.options.get(option):
                sizes += ["--" + option.replace("_", "-"), crate.options[option]]
        self.step("link", crate, output, ["--unproved", *objects, *sizes])

    def drop(self, package, name):
        """Forgets a program's own files, since there are a thousand programs."""
        for it in (self.scratch / "made" / package.name).glob(f"{name}.*"):
            it.unlink()

    def run_program(self, package, name, kind, work, status, input, output, ulimits, arguments, variables, signal):
        program, printed_to = work / name, work / "output"
        self.program(package, name, kind, program)
        (work / "tmp").mkdir()
        if input and not (package.folder / input).exists() or output and not (package.folder / output).exists():
            raise Skip("a file that a rule makes")
        limits = "".join(f"ulimit {it} || exit\n" for it in ulimits)
        after = ""
        if signal:
            after = f" &\nwhile [ ! -s $TEST_TMPDIR/output ] && kill -0 $!; do sleep 0.01; done\nkill -{signal} $!\nwait $!"
        script = f'{limits}"$@" < {package.folder / input if input else "/dev/null"} > "$TEST_TMPDIR/output"{after}\n'
        words = arguments or [work / "tmp"]
        done = subprocess.run(["sh", "-c", script, "sh", program, *words], cwd=self.rattle, capture_output=True,
                              timeout=TEST_SECONDS, env=os.environ | variables | {"TEST_TMPDIR": str(work)})
        printed = printed_to.read_bytes()
        wanted = (package.folder / output).read_bytes() if output else b""
        if done.returncode != status:
            raise Broken(f"ended with {done.returncode}, not {status}\n{done.stderr.decode(errors='replace')[:1500]}")
        self.compare(wanted, printed)

    @staticmethod
    def compare(wanted, printed):
        if wanted != printed:
            pairs = zip(wanted.splitlines() + [None], printed.splitlines() + [None])
            line = next((pair for pair in pairs if pair[0] != pair[1]), None)
            raise Broken(f"printed something else: wanted {line and line[0]}, got {line and line[1]}")

    def interpret(self, package, name, work, status, output):
        crate = self.crate(package.name, name)
        files = [self.file(it, "rtm") for it in [*self.below(crate), crate]]
        done = subprocess.run([self.compiler, "interpret", "--crate-name", name, "--output", work / "outcome", *files],
                              cwd=self.rattle, capture_output=True, timeout=STEP_SECONDS)
        first = (work / "outcome").read_text().split("\n")[0] if (work / "outcome").exists() else ""
        stopped = status in (PANICKED, OVERFLOWED)
        if done.returncode != int(stopped) or not (first.startswith("aborted") if stopped else first == f"returned {status}"):
            raise Broken(f"the interpreter ended with {done.returncode}: {first}\n{done.stderr.decode(errors='replace')[:1500]}")
        self.compare((package.folder / output).read_bytes() if output else b"", done.stdout)

    def check_errors(self, package, work, src, expected, deps, const_eval):
        crates = [self.crate(*package.label(it)) for it in deps]
        words = ["object", "--baseline"] if const_eval else ["interface"]
        words += ["--crate-name", "app", "--output", "/dev/null"] + ([] if crates else ["--library-crates", "app"])
        for it in crates:
            words += ["--interface", self.file(it, "rti")]
        for it in crates if const_eval else []:
            words += ["--codegen-interface", self.file(it, "rtc")]
        source = package.folder / src
        done = subprocess.run([self.compiler, *words, source.name], cwd=source.parent, capture_output=True, timeout=STEP_SECONDS)
        if done.returncode != 1:
            raise Broken(f"ended with {done.returncode}, not 1\n{done.stderr.decode(errors='replace')[:1500]}")
        if self.accept:
            (package.folder / expected).write_bytes(done.stderr)
        self.compare((package.folder / expected).read_bytes(), done.stderr)

    def run_script(self, script, package, programs, words, work):
        built = []
        for name in programs:
            self.program(package, name, "dev", work / name)
            built.append(work / name)
        (work / "tmp").mkdir()
        done = subprocess.run(["bash", script, *built, *words], cwd=self.rattle, stdout=subprocess.PIPE,
                              stderr=subprocess.STDOUT, timeout=STEP_SECONDS, env=os.environ | {"TEST_TMPDIR": str(work / "tmp")})
        if done.returncode:
            raise Broken(f"ended with {done.returncode}\n" + done.stdout.decode(errors="replace")[-3000:])

    def run_crate_tests(self, package, harnesses, tests, work):
        crate = self.crate(*package.label(tests))
        self.step("test-list", crate, work / "list", self.source_words(crate))
        self.run_script(self.rattle / "bazel/run_tests.sh", package, harnesses, [work / "list"], work)


def status(tests, unread):
    """What a run with no failure ends with. One that ran nothing, or could not read all, is no success."""
    if not tests:
        print("nothing that was asked for is there")
    return 0 if tests and not unread else 2


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("toolchain", type=pathlib.Path)
    parser.add_argument("rattle", type=pathlib.Path)
    parser.add_argument("scratch", type=pathlib.Path)
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 1)
    parser.add_argument("--only", default="", help="only tests whose label has this in it")
    parser.add_argument("--accept", action="store_true", help="write what the compiler says to the .stderr files, for you to review")
    parser.add_argument("--manual", action="store_true", help="also run the tests that are known not to pass yet")
    parser.add_argument("--list", action="store_true", help="only say what there is to run")
    parser.add_argument("packages", nargs="*", default=["tests"])
    asked = parser.parse_args()
    every = Packages(asked.toolchain.resolve(), asked.rattle.resolve(), asked.scratch.resolve())
    every.accept, every.manual = asked.accept, asked.manual

    tests, skipped, unread = [], [], []
    for start in asked.packages:
        for file in sorted((every.rattle / start).rglob("BUILD.bazel")):
            name = file.parent.relative_to(every.rattle).as_posix()
            try:
                package = every.package(name)
            except Exception as error:  # A file that isn't Python enough is reported below, not hidden.
                unread.append(f"//{name}: {type(error).__name__}: {error}")
                continue
            tests += [(package, it) for it in package.tests if asked.only in it.label]
            skipped += [(f"//{name}:{it}", why) for it, why in package.skipped]
    if asked.list:
        print(*[it.label for _, it in tests], sep="\n")
        print(f"{len(tests)} tests, {len(skipped)} skipped, {len(unread)} packages unread", *unread, sep="\n")
        return status(tests, unread)

    left, lock = collections.Counter(package.name for package, _ in tests), threading.Lock()
    results, start = collections.Counter(), time.monotonic()

    def run(item):
        number, (package, test) = item
        work = every.scratch / "work" / str(number)
        shutil.rmtree(work, ignore_errors=True)
        work.mkdir(parents=True)
        try:
            test.run(work)
            outcome, why = "ok", ""
        except Skip as reason:
            outcome, why = "skipped", str(reason)
        except (Broken, subprocess.TimeoutExpired, OSError) as reason:
            outcome, why = "FAILED", str(reason)
        shutil.rmtree(work, ignore_errors=True)
        with lock:
            results[outcome] += 1
            left[package.name] -= 1
            if outcome != "ok":
                print(f"{outcome:8}{test.label}" + (f": {why}" if why else ""), flush=True)
            if not left[package.name]:
                for name, crate in package.crates.items():
                    if (every.rattle / crate.root).name.startswith("main") or "harness" in name:
                        every.drop(package, name)

    with concurrent.futures.ThreadPoolExecutor(asked.jobs) as pool:
        list(pool.map(run, enumerate(tests)))
    if asked.only:
        skipped = []
    for reason, count in collections.Counter(why for _, why in skipped).most_common():
        print(f"not run: {count} of {reason}")
    print(*[f"unread: {it}" for it in unread], sep="\n")
    print(f"{results['ok']} passed, {results['FAILED']} failed, {results['skipped']} skipped, in {time.monotonic() - start:.0f} s")
    return 1 if results["FAILED"] else status(tests, unread)


if __name__ == "__main__":
    sys.exit(main())
