# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written for the Guizo project. The command that it tests was taken from Open Rattle
# (https://github.com/openrattleorg/rattle) at commit a0582d826dd6f805ca2345c12ac156852eceab3c.

"""Tests for `rust` in a manifest: the folder of a library of Cargo that a crate calls.

The compiler and Cargo are stand-ins, as in test_libc_image.py. The last layer runs the real ones, and runs
only when $RATTLE_COMPILER names a compiler package and `cargo` is in PATH.

Run: python3 -m unittest discover -s tests -v
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from test_build import Base, Fake, write
from test_cargo_guizo import SCRIPT, cargo_guizo

LIBRARY = '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\n'
CALLS = ('#[rust_path = "bridge"]\nunsafe extern "Rust" {\n    safe fn twice(n: u64) -> u64;\n}\n\n'
         'fn main() {\n    println!("{}", twice(21));\n}\n')


def write_manifest(folder, **more):
    crates = {folder.name: {"path": ".", "edition": "2024", "rust": "bridge"}}
    write(folder / "Rattle.json", json.dumps({"name": folder.name, "version": "0.1.0", "crates": crates, **more}))


def write_library(folder):
    write(folder / "bridge/Cargo.toml", LIBRARY % "bridge")
    write(folder / "bridge/src/lib.rs", "pub fn twice(n: u64) -> u64 { 2 * n }\n")


class Calls(Fake):
    """The stand-in for the compiler, and for a Cargo that makes the executable that it was asked for."""

    def __init__(self):
        super().__init__()
        self.cargo_status, self.imports = 0, b"imports"

    def __call__(self, command, cwd):
        if Path(command[0]).name == "cargo":
            self.calls.append((list(command), Path(cwd)))
            if self.cargo_status == 0:
                folder = Path(command[command.index("--manifest-path") + 1]).parent
                level = "release" if "--release" in command else "debug"
                image = Path(command[command.index("--target-dir") + 1]) / level / ("guizo_image_" + folder.name)
                image.parent.mkdir(parents=True, exist_ok=True)
                image.write_bytes(b"image" + b"".join(p.read_bytes() for p in sorted(folder.glob("*.*"))))
            return self.cargo_status, "", "" if self.cargo_status == 0 else "error[E0425]: no `twice`\n"
        done = super().__call__(command, cwd)
        if command[1] == "imports":
            (Path(cwd) / command[command.index("--output") + 1]).write_bytes(self.imports)
        return done

    def tools(self):
        return ["cargo" if Path(c[0]).name == "cargo" else c[1] for c, _ in self.calls]


class RustBase(Base):
    def setUp(self):
        super().setUp()
        self.fake = Calls()
        patcher = mock.patch.object(cargo_guizo, "run_compiler", self.fake)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.bin = self.tmp / "bin"
        write(self.bin / "cargo", "#!/bin/sh\n")
        (self.bin / "cargo").chmod(0o755)
        os.environ["PATH"] = str(self.bin)

    def program(self, name="hello"):
        folder = self.project(name)
        write_manifest(folder)
        write(folder / "src/main.rt", CALLS)
        write_library(folder)
        return folder


class Link(RustBase):
    def test_cargo_links_the_library_and_the_compiler_links_the_program_into_that(self):
        folder = self.program()
        code, _, err = self.build(folder)
        self.assertEqual(code, 0, err)
        self.assertEqual(self.fake.tools()[-4:], ["imports", "shims", "cargo", "link"])
        self.assertNotIn("build", self.fake.tools())  # the short way can't call it
        self.assertIn("Linking `hello` with `bridge`, through Cargo", err)
        self.assertEqual(err.count("nothing was proved"), 1)
        (link,) = self.fake.commands("link")
        made = folder / "target/debug/.rust"
        self.assertIn("--unproved", link)
        self.assertEqual(link[link.index("--image") + 1], str(made / "target/debug/guizo_image_hello"))
        self.assertEqual(link[link.index("--foreign-stack") + 1], str(2 << 20))
        self.assertTrue((folder / "target/debug/hello").is_file())

    def test_the_package_for_cargo_names_the_library_the_shims_and_the_imports(self):
        folder = self.program()
        self.build(folder)
        made = folder / "target/debug/.rust/hello"
        self.assertIn("bridge = { path = %s }" % json.dumps(str(folder / "bridge")),
                      (made / "Cargo.toml").read_text(encoding="utf-8"))
        root = (made / "main.rs").read_text(encoding="utf-8")
        (imports,) = made.glob("imports-*.o")
        for wanted in ("#![no_main]", '#[path = "hello.shims.rs"]', "extern crate bridge as _;", imports.name):
            self.assertIn(wanted, root)

    def test_a_second_build_asks_cargo_and_compiles_nothing_else(self):
        folder = self.program()
        self.build(folder)
        self.fake.calls.clear()
        code, _, err = self.build(folder)
        self.assertEqual((code, self.fake.tools()), (0, ["imports", "cargo"]), err)

    def test_a_program_that_calls_another_function_gets_another_object(self):
        folder = self.program()
        self.build(folder)
        made = folder / "target/debug/.rust/hello"
        (before,) = made.glob("imports-*.o")
        self.fake.imports = b"more imports"
        write(folder / "src/main.rt", CALLS + "// changed\n")
        self.assertEqual(self.build(folder)[0], 0)
        (after,) = made.glob("imports-*.o")
        self.assertNotEqual(before.name, after.name)

    def test_release_is_release_for_both(self):
        folder = self.program()
        code, _, err = self.build(folder, "--release")
        self.assertEqual(code, 0, err)
        (cargo,) = [c for c, _ in self.fake.calls if Path(c[0]).name == "cargo"]
        self.assertIn("--release", cargo)
        self.assertTrue((folder / "target/release/hello").is_file())

    def test_the_versions_are_those_of_the_librarys_own_lock(self):
        folder = self.program()
        write(folder / "bridge/Cargo.lock", "# one\n")
        self.build(folder)
        lock = folder / "target/debug/.rust/hello/Cargo.lock"
        self.assertEqual(lock.read_text(encoding="utf-8"), "# one\n")
        write(lock, "# one, and what Cargo adds\n")
        self.build(folder)
        self.assertEqual(lock.read_text(encoding="utf-8"), "# one, and what Cargo adds\n")
        write(folder / "bridge/Cargo.lock", "# two\n")
        self.build(folder)
        self.assertEqual(lock.read_text(encoding="utf-8"), "# two\n")


class Refused(RustBase):
    def test_an_error_of_cargo_is_shown_and_leaves_no_program(self):
        folder = self.program()
        self.fake.cargo_status = 101
        code, _, err = self.build(folder)
        self.assertEqual(code, 101)
        self.assertIn("no `twice`", err)
        self.assertIn("Cargo could not build what `hello` calls", err)
        self.assertFalse((folder / "target/debug/hello").exists())

    def test_without_cargo_the_message_says_where_to_get_it(self):
        folder = self.program()
        os.environ["PATH"] = str(self.tmp / "empty")
        code, _, err = self.build(folder)
        self.assertEqual(code, 101)
        self.assertIn("https://rustup.rs", err)

    def test_a_folder_with_no_cargo_toml_is_refused(self):
        folder = self.program()
        (folder / "bridge/Cargo.toml").unlink()
        code, _, err = self.build(folder)
        self.assertNotEqual(code, 0)
        self.assertIn("a folder with a Cargo.toml", err)

    def test_a_folder_outside_the_package_is_refused(self):
        folder = self.program()
        shutil.copytree(folder / "bridge", self.tmp / "outside")
        text = (folder / "Rattle.json").read_text(encoding="utf-8")
        write(folder / "Rattle.json", text.replace('"rust": "bridge"', '"rust": "../outside"'))
        self.assertNotEqual(self.build(folder)[0], 0)
        self.assertEqual(self.fake.calls, [])

    def test_cargo_runs_for_a_package_from_elsewhere_only_if_the_project_names_it(self):
        project = mock.Mock(runs_cargo=[], folder=Path("/work"))
        package = mock.Mock(source="archive", folder=self.program())
        package.name = "maps"
        entry = {"rust": "bridge"}
        with self.assertRaisesRegex(SystemExit, "runs_cargo"):
            cargo_guizo._rust_library(project, package, entry, "maps")
        project.runs_cargo = ["maps"]
        self.assertEqual(cargo_guizo._rust_library(project, package, entry, "maps").name, "bridge")


class Windows(RustBase):
    windows = True

    def test_windows_says_that_it_links_none_yet(self):
        code, _, err = self.build(self.program())
        self.assertEqual(code, 101, err)
        self.assertIn("links none on Windows yet", err)
        self.assertNotIn("cargo", self.fake.tools())


@unittest.skipUnless(os.environ.get("RATTLE_COMPILER") and sys.platform.startswith("linux") and shutil.which("cargo"),
                     "needs $RATTLE_COMPILER (a Linux package) and cargo")
class RealCompiler(unittest.TestCase):
    def test_a_program_and_its_test_call_a_library_of_cargo(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "hello"
            write_manifest(folder)
            write_library(folder)
            write(folder / "src/main.rt", CALLS + '\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn doubles() {\n'
                  '        assert_eq!(super::twice(4), 8);\n    }\n}\n')
            for words, wanted in ((["run"], "42\n"), (["run", "--release"], "42\n"), (["test"], "1 passed")):
                done = subprocess.run([sys.executable, str(SCRIPT), *words], cwd=folder, capture_output=True,
                                      text=True, encoding="utf-8")
                self.assertEqual(done.returncode, 0, done.stderr)
                self.assertIn(wanted, done.stdout)


if __name__ == "__main__":
    unittest.main()
