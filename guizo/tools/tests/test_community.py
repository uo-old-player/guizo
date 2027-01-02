# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import contextlib
import importlib.util
import io
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

GUIZO = Path(__file__).resolve().parents[2]


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


take = load("take_community", GUIZO / "community/take.py")
projects = load("projects", GUIZO / "ci/projects.py")


class Folder(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name).resolve()

    def build(self, name, text):
        (self.root / name).mkdir(parents=True, exist_ok=True)
        (self.root / name / "BUILD.bazel").write_text(text, encoding="utf-8")


class LacksTest(Folder):
    def lacks(self, **more):
        with mock.patch.object(take, "HERE", self.root):
            return take.lacks({"folder": "a", **more})

    def test_a_package_that_was_left_behind_is_found(self):
        self.build("a/zstd", 'deps = ["//digest/xxhash:xxhash"]\n')
        self.assertEqual(self.lacks(), ["a needs //digest/xxhash, which is not here: take it, or say why in `lacks`"])
        self.assertEqual(self.lacks(lacks={"digest": "Nobody read it."}), [])
        self.build("a/digest/xxhash", 'name = "xxhash"\n')
        self.assertEqual(self.lacks(), [])
        self.assertEqual(self.lacks(lacks={"digest": "Nobody read it."}), ["a lacks digest no more: take it out of `lacks`"])

    def test_what_names_no_package_of_the_project_is_not_missed(self):
        self.build("a", 'visibility = ["//visibility:public", "//b:__subpackages__"]  # "//gone:gone"\n'
                        'deps = ["//:here", "@rattle//library/std", "//conditions:default"]\n')
        self.assertEqual(self.lacks(), [])


class TakeTest(Folder):
    """take.py on a folder of its own, with a clone made here as the origin of each project."""

    def setUp(self):
        super().setUp()
        self.here, self.clones = self.root / "community", self.root / "clones"
        (self.here / "fixes").mkdir(parents=True)
        (self.here / "README.md").write_text(take.MARK, encoding="utf-8")
        patched = mock.patch.multiple(take, HERE=self.here, LIST=self.here / "files.txt", README=self.here / "README.md",
                                      FIXES=self.here / "fixes", RESULTS=self.here / "results.jsonl")
        patched.start()
        self.addCleanup(patched.stop)
        self.commits = {}

    def git(self, clone, *words):
        words = ["git", "-C", str(clone), "-c", "user.name=a", "-c", "user.email=a@example.org",
                 "-c", "core.autocrlf=false", "-c", "commit.gpgsign=false", *words]
        return subprocess.run(words, check=True, capture_output=True).stdout.decode().strip()

    def origin(self, folder, text):
        """Commits `text` as the source of the project, and names that commit in community.toml."""
        clone = self.clones / f"o__{folder}"
        clone.mkdir(parents=True, exist_ok=True)
        self.git(clone, "init", "-q")
        (clone / "LICENSE").write_bytes(b"free\n")
        (clone / "lib.rt").write_bytes(text)
        self.git(clone, "add", ".")
        self.git(clone, "commit", "-q", "-m", "x")
        self.commits[folder] = self.git(clone, "rev-parse", "HEAD")
        (self.here / "community.toml").write_text("".join(
            f'[[origin]]\nfolder = "{name}"\nrepository = "https://github.com/o/{name}"\ncommit = "{commit}"\n'
            'licence = "MIT"\nby = "o"\nwhat = "w"\ntake = ["."]\nchanges = "c"\n'
            for name, commit in sorted(self.commits.items())), encoding="utf-8")

    def run_take(self, *words):
        """The exit status, or what it stopped with, and what it said."""
        said = io.StringIO()
        with mock.patch.object(sys, "argv", ["take.py", *map(str, words)]), contextlib.redirect_stdout(said):
            try:
                status = take.main()
            except (SystemExit, subprocess.CalledProcessError) as error:
                status = str(error)
        return status, said.getvalue()

    def everything(self):
        return {it.relative_to(self.here).as_posix(): it.read_bytes() for it in self.here.rglob("*") if it.is_file()}

    def taken(self, *folders):
        for folder in folders:
            self.origin(folder, b"one\n")
        self.assertEqual(self.run_take(self.clones)[0], 0)

    def test_a_source_that_is_not_there_leaves_the_folders_as_they_were(self):
        self.taken("a", "b")
        self.origin("a", b"two\n")
        (self.clones / "o__b").rename(self.clones / "gone")
        before = self.everything()
        self.assertNotEqual(self.run_take(self.clones)[0], 0)
        self.assertEqual(self.everything(), before)

    def test_a_patch_that_does_not_apply_leaves_the_folder_as_it_was(self):
        self.taken("a")
        self.origin("a", b"two\n")
        (self.here / "fixes/a.patch").write_bytes(b"--- a/lib.rt\n+++ b/lib.rt\n@@ -1 +1 @@\n-other\n+new\n")
        before = self.everything()
        self.assertNotEqual(self.run_take(self.clones)[0], 0)
        self.assertEqual(self.everything(), before)

    def test_a_change_that_files_txt_does_not_know_is_not_written_over(self):
        self.taken("a")
        (self.here / "a/lib.rt").write_bytes(b"by hand\n")
        self.assertIn("would lose them", str(self.run_take(self.clones)[0]))
        self.assertEqual((self.here / "a/lib.rt").read_bytes(), b"by hand\n")

    def measure(self):
        """Records one passing result of `a`, as measured on what is here."""
        run = self.root / "run.jsonl"
        run.write_text(json.dumps(["a", "", "t", "passes", "8 passed"]) + "\n", encoding="utf-8")
        self.assertEqual(self.run_take("--record", run, "--tested", self.here, "--compiler", "c1")[0], 0)

    def page(self):
        return (self.here / "README.md").read_text(encoding="utf-8")

    def test_a_result_is_not_shown_for_files_that_it_was_not_measured_on(self):
        self.taken("a")
        self.measure()
        self.assertIn("8 pass, and 0 libraries and programs compile. Measured with c1.", self.page())
        self.assertEqual(self.run_take("--check")[0], 0)
        self.origin("a", b"two\n")
        self.assertEqual(self.run_take(self.clones)[0], 0)
        self.assertIn("Not measured for these files.", self.page())
        status, said = self.run_take("--check")
        self.assertEqual(status, 1)
        self.assertIn("what it says of a is not of these files", said)

    def test_a_patch_that_is_not_what_made_the_folder_is_refused(self):
        self.origin("a", b"one\n")
        fix = self.here / "fixes/a.patch"
        fix.write_bytes(b"--- a/lib.rt\n+++ b/lib.rt\n@@ -1 +1 @@\n-one\n+fixed\n")
        self.assertEqual(self.run_take(self.clones)[0], 0)
        self.assertEqual(self.run_take("--check")[0], 0)
        fix.write_bytes(fix.read_bytes().replace(b"+fixed", b"+fixed again"))
        status, said = self.run_take("--check")
        self.assertEqual(status, 1)
        self.assertIn("fixes/a.patch is not what changed a", said)


class ResultsTest(Folder):
    def run_projects(self, *words):
        """Runs it on a project with one package, whose one target gives `state`."""
        def one_package(packages, project, name, scratch, box):
            self.assertEqual(list(scratch.iterdir()), [])
            return [[project, name, "x", "compiles", "new"]]
        self.build("in/a", "")
        words = ["projects.py", "toolchain", "rattle", str(self.root / "scratch"), str(self.root / "in/a"), "--trusted", *words]
        with mock.patch.object(projects, "one_package", one_package), mock.patch.object(projects, "Project"), \
                mock.patch.object(sys, "argv", words), contextlib.redirect_stdout(io.StringIO()), \
                contextlib.redirect_stderr(io.StringIO()):
            return projects.main()

    def test_an_update_keeps_the_other_projects_and_nothing_old_of_this_one(self):
        results = self.root / "results.jsonl"
        old = [["a", "", "gone", "passes", ""], ["b", "", "y", "passes", ""]]
        results.write_text("".join(json.dumps(line) + "\n" for line in old), encoding="utf-8")
        self.assertEqual(self.run_projects("--results", str(results), "--update"), 0)
        lines = [json.loads(line) for line in results.read_text(encoding="utf-8").splitlines()]
        self.assertEqual(lines, [["a", "", "x", "compiles", "new"], ["b", "", "y", "passes", ""]])
        self.run_projects("--results", str(results))
        self.assertEqual(len(results.read_text(encoding="utf-8").splitlines()), 1)

    def test_what_an_earlier_run_built_is_not_used_again(self):
        (self.root / "scratch/a/made").mkdir(parents=True)
        self.assertEqual(self.run_projects(), 0)

    def test_a_project_is_never_in_the_folder_that_is_removed(self):
        self.build("in/a", "")
        words = ["projects.py", "toolchain", "rattle", str(self.root / "in"), str(self.root / "in/a"), "--trusted"]
        with mock.patch.object(sys, "argv", words), contextlib.redirect_stderr(io.StringIO()):
            self.assertRaises(SystemExit, projects.main)
        self.assertTrue((self.root / "in/a/BUILD.bazel").exists())


if __name__ == "__main__":
    unittest.main()
