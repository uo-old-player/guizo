# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo tree --unsafe` and `--why`, of the list `unsafe.allow` that `add` and `update` read, and of
`clean --keep`. No connection is opened.

Run: python3 -m unittest discover -s tests -v
"""

import hashlib
import io
import json
import os
import unittest
import zipfile
from unittest import mock

import test_add_name
import test_git
import test_update
from test_build import Base, write
from test_cargo_guizo import cargo_guizo
from test_metadata import entry, write_archive, write_program

SAFE = '''// unsafe in a comment is no code
/* nor unsafe here */
pub fn a() -> &'static str { "unsafe" }
pub fn b(unsafe_one: u8) -> u8 { unsafe_one }
'''
UNSAFE = SAFE + '''pub unsafe fn c() {}
pub fn d() {
    unsafe { c() }
}
'''


class Unsafe(Base):
    def setUp(self):
        super().setUp()
        self.app = self.work / "app"
        self.app.mkdir()
        write_program(self.app, {})

    def package(self, name, text, requires=None):
        """A package in a folder beside the program."""
        manifest = {"name": name, "version": "0.1.0", "crates": {name: {"path": "."}}}
        if requires:
            manifest["requires"] = requires
        write(self.work / name / "Rattle.json", json.dumps(manifest))
        write(self.work / name / "src/lib.rt", text)
        return self.work / name

    def archive(self, name, text):
        """The path and the sha256 of an archive."""
        path = self.tmp / ("%s-0.1.0.zip" % name)
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("%s-0.1.0/Rattle.json" % name, json.dumps(
                {"name": name, "version": "0.1.0", "crates": {name: {"path": "."}}}))
            z.writestr("%s-0.1.0/src/lib.rt" % name, text)
        return path, hashlib.sha256(path.read_bytes()).hexdigest()

    def allow(self, *names):
        write(self.app / ".rattle/config.toml", "[unsafe]\nallow = %s\n" % json.dumps(names))

    def add(self, *argv):
        return self.run_in(self.app, "add", *argv)

    def listed(self):
        return sorted(json.loads((self.app / "Rattle.json").read_text())["packages"])

    def test_the_tree_counts_the_word_in_code_only(self):
        self.package("low", UNSAFE)
        self.package("mid", SAFE, {"low": "0.1.0"})
        self.add("--path", "../low")
        self.add("--path", "../mid")
        code, out, err = self.run_in(self.app, "tree", "--unsafe", "--charset", "ascii")
        self.assertEqual(code, 0, err)
        self.assertRegex(out, r"low v0\.1\.0 \(.*\) \[2 unsafe\]\n")
        self.assertRegex(out, r"mid v0\.1\.0 \(.*\) \[no unsafe\]\n")
        self.assertTrue(out.endswith("\n\nlow: src/lib.rt:5, src/lib.rt:7\n"), out)
        self.assertNotIn("unsafe", self.run_in(self.app, "tree")[1])

    def test_an_archive_is_read_and_one_that_is_not_here_is_unknown(self):
        _, digest = self.archive("low", UNSAFE)
        write_program(self.app, {"low": entry("0.1.0", digest, "low"), "far": entry("0.1.0", "0" * 64, "far")})
        code, out, err = self.run_in(self.app, "tree", "--unsafe", "--archives", str(self.tmp))
        self.assertEqual(code, 0, err)
        self.assertIn("low v0.1.0 [2 unsafe]", out)
        self.assertIn("[unsafe code: unknown, its source is not here]", out)
        self.allow("low")
        code, out, _ = self.run_in(self.app, "tree", "--unsafe", "--archives", str(self.tmp))
        self.assertEqual(code, 101)
        self.assertIn("far: not read, and `unsafe.allow` does not name it", out)

    def test_the_list_refuses_a_folder_and_an_archive_and_changes_nothing(self):
        self.package("low", UNSAFE)
        address = self.archive("arch", UNSAFE)[0].as_uri()
        self.allow()
        for words in (["--path", "../low"], [address]):
            code, _, err = self.add(*words)
            self.assertEqual(code, 1, err)
            self.assertIn("refused (unsafe)", err)
            self.assertIn("0.1.0 has `unsafe` at src/lib.rt:5, src/lib.rt:7, and `unsafe.allow` of", err)
        self.assertEqual(self.listed(), [])
        self.allow("low", "arch")
        for words in (["--path", "../low"], [address]):
            code, _, err = self.add(*words)
            self.assertEqual(code, 0, err)
        self.assertEqual(self.listed(), ["arch", "low"])

    def test_safe_code_needs_no_place_in_the_list_and_no_list_refuses_nothing(self):
        self.package("low", UNSAFE)
        self.package("mid", SAFE)
        self.assertEqual(self.add("--path", "../low")[0], 0)
        self.allow()
        self.assertEqual(self.add("--path", "../mid")[0], 0)
        code, out, _ = self.run_in(self.app, "tree", "--unsafe")
        self.assertEqual(code, 101)
        self.assertIn("low: src/lib.rt:5, src/lib.rt:7, and `unsafe.allow` does not name it", out)
        self.allow("low")
        self.assertEqual(self.run_in(self.app, "tree", "--unsafe")[0], 0)

    def test_an_entry_of_an_index_is_fetched_only_for_the_list(self):
        path, digest = self.archive("low", UNSAFE)
        listed = {"version": "0.1.0", "url": path.as_uri(), "sha256": digest}
        with mock.patch.object(cargo_guizo, "_vendor_fetch", side_effect=AssertionError("fetched")):
            cargo_guizo.refuse_unsafe_entry("low", listed, self.app)
        self.allow()
        with self.assertRaisesRegex(cargo_guizo.Refusal, "low 0.1.0 has `unsafe` at"):
            cargo_guizo.refuse_unsafe_entry("low", listed, self.app)
        path.unlink()
        with self.assertRaisesRegex(cargo_guizo.Refusal, "asks to read low first, and could not read"):
            cargo_guizo.refuse_unsafe_entry("low", listed, self.app)

    def test_a_list_of_another_form_is_refused(self):
        write(self.app / ".rattle/config.toml", '[unsafe]\nallow = "low"\n')
        code, _, err = self.run_in(self.app, "tree", "--unsafe")
        self.assertEqual(code, 1)
        self.assertIn("has to be a list of the names of packages", err)


def unsafe_archive(name, _entry, _archives, _offline):
    """What `_vendor_fetch` gives for an entry whose archive has unsafe code."""
    file = io.BytesIO()
    with zipfile.ZipFile(file, "w") as z:
        z.writestr("%s-0.1.0/Rattle.json" % name, json.dumps(
            {"name": name, "version": "0.1.0", "crates": {name: {"path": "."}}}))
        z.writestr("%s-0.1.0/src/lib.rt" % name, UNSAFE)
    return file.getvalue(), None


class OtherWaysIn(unittest.TestCase):
    """An index and a repository, with what the tests of those commands set up."""

    def case(self, kind):
        case = type("Case", (kind,), {"nothing": lambda self: None})("nothing")
        case.setUp()
        self.addCleanup(case.doCleanups)
        write(case.prog / ".rattle/config.toml", "[unsafe]\nallow = []\n")
        fetch = mock.patch.object(cargo_guizo, "_vendor_fetch", unsafe_archive)
        fetch.start()
        self.addCleanup(fetch.stop)
        return case

    def test_a_name_of_an_index_is_refused(self):
        case = self.case(test_add_name.AddByNameTests)
        case.index.add("tiny", {"0.1.0": {}})
        self.assertIn("tiny 0.1.0 has `unsafe` at", case.run_add("tiny", code=1)[1])
        self.assertFalse(case.manifest.exists())

    def test_an_update_is_refused_and_writes_nothing(self):
        case = self.case(test_update.UpdateTests)
        case.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        case.program({"http": test_update.entry("http", "0.1.0")})
        before = case.manifest.read_text()
        self.assertIn("http 0.1.1 has `unsafe` at", case.run_update(code=1)[1])
        case.assert_untouched(before)

    def test_a_repository_is_refused(self):
        case = self.case(test_git.GitTests)
        case.tiny()
        write(case.repo / "src/lib.rt", UNSAFE)
        case.commit()
        self.assertIn("tiny 0.1.0 has `unsafe` at", case.add(code=1)[1])


class Why(Base):
    def tree(self, packages, requires, *argv):
        folder = self.work / "app"
        folder.mkdir(exist_ok=True)
        entries = {name: entry("0.1.0", write_archive(self.tmp, name, "0.1.0", below)[1], name)
                   for name, below in packages.items()}
        write_program(folder, entries, requires=requires)
        return self.run_in(folder, "tree", "--archives", str(self.tmp), "--charset", "utf8", *argv)

    def test_the_way_up_to_the_program(self):
        code, out, err = self.tree({"web": {"util": "0.1.0", "core": "0.1.0"}, "util": {"core": "0.1.0"}, "core": None, "tool": None},
                                   {"web": "0.1.0", "core": "0.1.0", "tool": "0.1.0"}, "--why", "core")
        self.assertEqual(code, 0, err)
        self.assertEqual(out.splitlines(), [
            "core v0.1.0",
            "├── the program (needs 0.1.0)",
            "├── util v0.1.0 (needs 0.1.0)",
            "│   └── web v0.1.0 (needs 0.1.0)",
            "│       └── the program (needs 0.1.0)",
            "└── web v0.1.0 (needs 0.1.0) (*)",
        ])

    def test_a_package_that_nothing_needs_and_one_that_is_not_there(self):
        code, out, _ = self.tree({"web": None, "old": None}, {"web": "0.1.0"}, "--why", "old")
        self.assertEqual((code, out), (0, "old v0.1.0\nNothing needs it. `cargo guizo remove old` takes it out\n"))
        code, _, err = self.tree({"web": None}, None, "--why", "wbe")
        self.assertEqual(code, 1)
        self.assertIn('no package "wbe" is in `packages`. It has: web', err)

    def test_two_questions_are_refused(self):
        self.assertEqual(self.tree({"web": None}, None, "--why", "web", "--unsafe")[0], 1)


class Keep(Base):
    def test_the_oldest_files_go_until_the_rest_fits(self):
        folder = self.project()
        for at, name in enumerate(("debug/old", "debug/deep/older", "release/new", "packages/newest")):
            path = folder / "target" / name
            write(path, "x" * 1024)
            when = 1_000_000 + (at if name != "debug/deep/older" else -1)
            os.utime(path, (when, when))
        code, _, err = self.run_in(folder, "clean", "--keep", "3K")
        self.assertEqual(code, 0, err)
        self.assertIn("Removed 1 file, 1.0KiB total, and kept 3.0KiB", err)
        self.assertFalse((folder / "target/debug/deep").exists())
        self.run_in(folder, "clean", "--keep", "2047")
        self.assertEqual([p.name for p in (folder / "target").rglob("*") if p.is_file()], ["newest"])
        self.assertIn("Removed 0 files", self.run_in(folder, "clean", "--keep", "1G")[2])
        self.run_in(folder, "clean", "--keep", "0")
        self.assertFalse((folder / "target").exists())

    def test_what_went_is_built_again_and_what_stayed_is_not(self):
        folder = self.two_crates()
        self.assertEqual(self.build(folder)[0], 0)
        whole = {p for p in (folder / "target").rglob("*") if p.is_file()}
        for path in whole:
            os.utime(path, (2_000_000, 2_000_000))
        gone = next(p for p in whole if ".fingerprint" not in p.parts)
        os.utime(gone, (1_000_000, 1_000_000))
        size = sum(p.stat().st_size for p in whole)
        self.run_in(folder, "clean", "--keep", str(size - 1))
        self.assertFalse(gone.exists())
        self.assertEqual(self.build(folder)[0], 0)
        self.assertTrue(gone.exists())

    def test_a_size_is_a_number_with_a_unit(self):
        for text, size in (("0", 0), ("1000", 1000), ("1K", 1024), ("1.5m", 1536 * 1024), ("2GiB", 2 << 30), ("1TB", 1 << 40)):
            self.assertEqual(cargo_guizo.size_in_bytes(text), size)
        for text in ("", "G", "-1", "1X", "1 G", "nan"):
            self.assertRaises(cargo_guizo.argparse.ArgumentTypeError, cargo_guizo.size_in_bytes, text)


if __name__ == "__main__":
    unittest.main()
