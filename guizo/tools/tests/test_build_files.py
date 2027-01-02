# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""A BUILD.bazel file of another project is read, and nothing of it runs."""

import ast
import collections
import contextlib
import io
import os
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "guizo/ci"))
import build_files  # noqa: E402
import projects  # noqa: E402
import quick_tests  # noqa: E402

HOSTILE = {
    "the module behind a rule": 'glob.__func__.__globals__["subprocess"].run(["sh", "-c", "touch {mark}"])',
    "the classes behind a text": '"".__class__.__mro__[1].__subclasses__()',
    "a rule as a value": "rattle_library(name = glob)",
    "an import": "import os",
    "a function": "def f():\n    pass",
    "a lambda": "x = (lambda: 1)()",
    "a form with a width": 'x = "%1000000000d" % 1',
    "a form that looks attributes up": 'x = "{0.__class__}".format(1)',
    "a text that doubles": "x = 'a' * 100\n" + "x = x + x\n" * 40,
    "a product": "x = 'a' * 1000000000",
    "a range": "x = [i for i in range(1000000000)]",
    "many rounds": "x = [1 for a in range(9999) for b in range(9999)]",
    "a crate out of the scratch folder": 'rattle_library(name = "../../out")',
    "a root out of the project": 'rattle_library(name = "a", root = "../../../etc/passwd")',
    "an absolute root": 'rattle_library(name = "a", root = "//../etc:passwd")',
    "files out of the project": 'x = glob(["../**"])',
    "all files of the machine": 'x = glob(["/**"])',
}


def package(folder, text):
    (folder / "one").mkdir(exist_ok=True)
    (folder / "one/BUILD.bazel").write_text(text, encoding="utf-8")
    return quick_tests.Packages(folder, folder, folder / "scratch").package("one")


class BuildFiles(unittest.TestCase):
    def setUp(self):
        self.place = tempfile.TemporaryDirectory()
        self.addCleanup(self.place.cleanup)
        self.folder = pathlib.Path(self.place.name).resolve()

    def test_a_hostile_file_is_refused_and_does_nothing(self):
        for title, text in HOSTILE.items():
            with self.subTest(title):
                mark = self.folder / "mark"
                with self.assertRaises(build_files.Refused):
                    package(self.folder, text.replace("{mark}", mark.as_posix()))
                self.assertFalse(mark.exists())

    def test_a_package_out_of_the_project_is_refused(self):
        with self.assertRaises(build_files.Refused):
            quick_tests.Packages(self.folder, self.folder, self.folder).package("../else")

    def test_what_such_files_are_made_of_is_read(self):
        read = package(self.folder, """
load("//bazel:rules.bzl", "rattle_library", "rattle_test")
load(":own.bzl", "TOOL", "own_test")
NAMES = ["a", "b"] + [it + "2" for it in ("c", "d") if it != "d"]
[rattle_library(name = it, deps = [":%s" % other for other in NAMES if other < it]) for it in NAMES]
rattle_test(name = "a_test", crate = ":a", size = "small" if 1 << 4 == 16 else "large")
own_test(name = "x_test", data = [":a"] + TOOL.data, env = TOOL.env)
filegroup(name = "all", srcs = glob(["*.bazel"]) + select({"//conditions:default": ["z"]}))
[own_test(name = "%s_%d_test" % (key.removesuffix("k"), number)) for key, number in ({"ak": 1} | {"bk": 2}).items()]
""")
        self.assertEqual([it for it in read.crates if "." not in it and "harness" not in it], ["a", "b", "c2"])
        self.assertEqual(read.crates["c2"].deps, ["//library/core", ":a", ":b"])
        self.assertEqual(read.skipped, [("x_test", "own_test"), ("a_1_test", "own_test"), ("b_2_test", "own_test")])

    def test_every_file_of_this_repository_is_read(self):
        rattle = ROOT / "rattle"
        every = quick_tests.Packages(self.folder, rattle, self.folder)
        wrong = []
        for file in rattle.rglob("BUILD.bazel"):
            try:
                every.package(file.parent.relative_to(rattle).as_posix())
            except build_files.Refused as error:
                wrong.append(f"{file}: {error}")
        self.assertEqual(wrong, [])

    def test_no_script_here_runs_a_text(self):
        for file in (ROOT / "guizo/ci").glob("*.py"):
            for node in ast.walk(ast.parse(file.read_text(encoding="utf-8"))):
                if isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
                    self.assertNotIn(node.func.id, ("exec", "eval"), f"{file.name}:{node.lineno}")

    def test_the_compiler_of_a_boxed_project_sees_no_more_than_it_needs(self):
        it = projects.Project(pathlib.Path("/t"), pathlib.Path("/r"), pathlib.Path("/p"), pathlib.Path("/s"), "image")
        command = it.boxed(["/t/bin/rattle", "mir"])
        self.assertEqual(command[command.index("--network") + 1], "none")
        seen = [word.removeprefix("--volume=") for word in command if word.startswith("--volume=")]
        places = [str(pathlib.Path(place)) for place in ("/t", "/r", "/p", "/s")]
        self.assertEqual(seen, [f"{place}:{place}:ro" for place in places[:3]] + [f"{places[3]}:{places[3]}"])
        self.assertEqual(command[-2:], ["/t/bin/rattle", "mir"])

    def test_a_run_that_was_not_whole_is_no_success(self):
        for counts, status in (({"passes": 2, "skipped": 1}, 0), ({}, 2), ({"passes": 2, "late": 1}, 2), ({"passes": 2, "unread": 1}, 2),
                               ({"late": 1, "fails": 1}, 1), ({"refused": 1}, 1), ({"tests refused": 1}, 1)):
            self.assertEqual(projects.status(collections.Counter(counts)), status, counts)
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual([quick_tests.status(*it) for it in ((["a"], []), ([], []), (["a"], ["b"]))], [0, 2, 2])

    def test_what_a_project_declares_and_this_cannot_run_has_a_line(self):
        for name, text in {"well": 'load(":own.bzl", "own_test")\nown_test(name = "x_test")\n', "broken": "x = (\n"}.items():
            (self.folder / name).mkdir()
            (self.folder / name / "BUILD.bazel").write_text(text)
        read = projects.Project(self.folder, self.folder, self.folder, self.folder, "image")
        self.assertEqual(projects.one_package(read, "p", "well", self.folder, "image"), [["p", "well", "x_test", "skipped", "the rule own_test"]])
        self.assertEqual([it[2:4] for it in projects.one_package(read, "p", "broken", self.folder, "image")], [["-", "unread"]])

    @unittest.skipIf(os.name == "nt", "making a symbolic link needs a right on Windows")
    def test_links_that_leave_the_project_are_found(self):
        (self.folder / "p/in").mkdir(parents=True)
        (self.folder / "p/file").write_text("")
        for name, end in {"good": "file", "out": "../else", "whole": "/", "in/round": ".."}.items():
            (self.folder / "p" / name).symlink_to(end)
        self.assertEqual(projects.leaving_links(self.folder / "p"), ["in/round", "out", "whole"])


if __name__ == "__main__":
    unittest.main()
