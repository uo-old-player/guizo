# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo tree --can`, and of the table `[permissions]` that `add`, `update` and `build` read. No
connection is opened.

Run: python3 -m unittest discover -s tests -v
"""

import hashlib
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

import test_add_name
import test_git
import test_update
from test_build import Base, write
from test_cargo_guizo import cargo_guizo
from test_metadata import entry, write_program

CLOCK = "pub fn now() { let _ = std::time::Instant::now(); }\n"
FILES = "pub fn read() { let _ = std::fs::read(\"a\"); }\n"
PLAIN = '''// std::fs::read in a comment is no code
/* nor asm!() here */
pub fn a() -> &'static str { "std::net::TcpStream unsafe" }
'''


def reach(files, **others):
    """{kind: [(file, line, what)]} of the package `it`, read with the packages `others`."""
    def named(it):
        return it if type(it) is dict else {"src/lib.rt": it}
    return cargo_guizo._Reach({"it": named(files), **{n: named(it) for n, it in others.items()}}).found["it"]


def kinds(files, **others):
    return sorted(reach(files, **others))


class Rules(unittest.TestCase):
    """What each kind is, one test for each."""

    def check(self, kind, *texts):
        for text in texts:
            with self.subTest(text):
                self.assertEqual(kinds(text), [kind] if kind else [])

    def test_files(self):
        self.check("files", FILES, "use std::fs::File;", "use std::os::unix::fs::symlink;",
                   "use std::path::Path; fn f(p: &Path) -> bool { p.exists() }",
                   "use std::path::absolute;", "use std::os::fd::OwnedFd;")

    def test_network(self):
        self.check("network", "use std::net::TcpStream;", "fn f() { std::net::UdpSocket::bind(\"a\"); }",
                   "use std::os::unix::net::UnixStream;")

    def test_programs(self):
        self.check("programs", "use std::process::Command;", "use std::os::unix::process::CommandExt;")

    def test_environment(self):
        self.check("environment", "fn f() { std::env::var(\"HOME\"); }", "fn f() { env!(\"HOME\"); }",
                   "fn f() { option_env!(\"TOKEN\"); }")

    def test_clock_and_random(self):
        self.check("clock", CLOCK, "use std::time::SystemTime;", "fn f() { std::arch::x86_64::_rdtsc(); }")
        self.check("random", "use std::hash::RandomState;", "fn f() { std::os::linux::getrandom(b, 0); }",
                   "fn f() { core::arch::x86_64::_rdrand64_step(v); }")

    def test_unsafe(self):
        self.check("unsafe", "pub unsafe fn f() {}")

    def test_foreign_code_assembly_and_system_calls_reach_everything(self):
        self.check("everything", "extern \"C\" { fn getpid() -> i32; }", "extern { fn getpid() -> i32; }",
                   "fn f() { asm!(\"nop\"); }", "core::arch::global_asm!(\"nop\");", "use std::arch::asm;",
                   "#[no_mangle] pub fn write() {}", "#[export_name = \"write\"] pub fn f() {}",
                   "fn f() { std::os::linux::socket(2, 1, 0); }", "use std::os::linux::*;",
                   "fn f() { libc::getpid(); }")

    def test_nothing(self):
        self.check(None, PLAIN, "use std::net::{IpAddr, SocketAddr};", "use std::time::Duration;",
                   "use std::process::{ExitCode, exit};", "use std::env::consts::OS;", "use std::path::Path;",
                   "use std::{fmt, io};", "extern \"C\" fn back(n: i32) {}", "fn f() { env!(\"CARGO_PKG_NAME\"); }",
                   "fn f(it: Mine) -> bool { it.exists() && it.metadata() }", "use std::os::unix::ffi::OsStrExt;",
                   "fn f() { let std = 1; let fs = std; println!(\"{}\", std); }", "mod fs { pub fn read() {} }")

    def test_the_place_is_the_line_and_the_name(self):
        self.assertEqual(reach("\n\n" + FILES), {"files": [("src/lib.rt", 3, "std::fs::read")]})

    def test_a_library_of_cargo_runs_code_in_a_build(self):
        manifest = json.dumps({"crates": {"it": {"path": ".", "rust": "bridge"}}})
        files = {"Rattle.json": manifest, "src/lib.rt": "", "bridge/src/lib.rs": "",
                 "bridge/Cargo.toml": "[package]\nname = \"bridge\"\n"}
        self.assertEqual(kinds(files), ["build"])
        self.assertIn(("bridge/build.rs", 1, "a build script"), reach({**files, "bridge/build.rs": ""})["build"])
        for more in ("[dependencies]\nserde = \"1\"\n", "[build-dependencies]\ncc = {version = \"1\"}\n",
                     "[target.'cfg(unix)'.dependencies]\nlibc = \"0.2\"\n", "[dependencies]\na = {path = \"../../a\"}\n",
                     "[broken\n"):
            with self.subTest(more):
                self.assertEqual(kinds({**files, "bridge/Cargo.toml": more}), ["build", "everything"])
        self.assertEqual(kinds({**files, "bridge/Cargo.toml": "[dependencies]\na = {path = \"a\"}\n"}), ["build"])
        self.assertIn("bridge/Cargo.toml", [it[0] for it in reach(
            {**files, "bridge/Cargo.toml": "[lib]\nproc-macro = true\n"})["build"]])
        # A Cargo.toml that no crate names is not used.
        self.assertEqual(kinds({"src/lib.rt": "", "Cargo.toml": "[dependencies]\nserde = \"1\"\n"}), [])


class Names(unittest.TestCase):
    """A path under another name."""

    def check(self, kind, *texts, **others):
        for text in texts:
            with self.subTest(text):
                self.assertIn(kind, kinds(text, **others))

    def test_a_use_with_another_name_or_a_list(self):
        self.check("files", "use std::fs as f;", "use std::{io, fs as f};", "use std::{self as s}; fn f() { s::fs::read(); }",
                   "use ::std::fs;", "use std::{io, os::{unix::{ffi, fs::symlink}}};", "use {std::fs, std::io};")

    def test_the_whole_library_under_another_name(self):
        self.check("files", "use std as s; fn f() { s::fs::read(); }", "extern crate std as s; fn f() { s::fs::read(); }",
                   "use std::*; fn f() { fs::read(); }", "use std::os as o; use o::unix::*;  use fs::symlink;")
        self.check("everything", "use std::os as o; use o::linux as l; fn f() { l::open(p, 0, 0); }",
                   "use std::os::linux; fn f() { linux::open(p, 0, 0); }")

    def test_a_name_of_another_file_or_module(self):
        for text in ("use crate::a::s; fn f() { s::fs::read(); }", "fn f() { crate::a::s::fs::read(); }",
                     "use super::a::*; fn f() { s::fs::read(); }", "use crate::a::s::{fs as q};"):
            with self.subTest(text):
                self.assertEqual({it[0] for it in reach({"src/a.rt": "pub use std as s;", "src/b.rt": text})["files"]},
                                 {"src/b.rt"})

    def test_core_and_alloc_are_std(self):
        self.check("everything", "use core::arch::asm as a;", "use alloc::os::linux::open;")

    def test_a_type_and_a_qualified_path(self):
        self.check("files", "type F = std::fs::File; fn f() { F::open(\"a\"); }", "fn f() { <std::fs::File>::open(\"a\"); }",
                   "fn f() -> r#std::r#fs::File {}", "fn f() { std :: /* a */ fs // b\n :: read(\"a\"); }")

    def test_what_another_package_hands_on(self):
        hands_on = "pub use std::fs; pub use std as all; pub type F = std::fs::File; pub mod deep { pub use std::fs::*; }"
        for text in ("use low::fs;", "fn f() { low::fs::read(\"a\"); }", "use low::all; fn f() { all::fs::read(\"a\"); }",
                     "fn f() { low::F::open(\"a\"); }", "fn f() { low::deep::read(\"a\"); }",
                     "use low::*; fn f() { fs::read(\"a\"); }", "extern crate low as l; fn f() { l::fs::read(\"a\"); }",
                     "use low as l; use l::fs as q;"):
            with self.subTest(text):
                self.assertEqual(kinds(text, low=hands_on), ["files"])
                self.assertEqual(kinds(text), [])  # nothing without that package
        self.assertEqual(kinds("use mid::m::fs;", mid="pub mod m { pub use low::fs; }", low=hands_on), ["files"])

    def test_a_function_of_another_package_counts_there(self):
        self.assertEqual(kinds("fn f() { low::read(); }", low=FILES), [])

    def test_a_value_of_another_package(self):
        low = "pub fn at() -> std::path::PathBuf { todo!() }"
        self.assertEqual(kinds("fn f() { low::at().exists(); }", low=low), ["files"])
        self.assertEqual(kinds("fn f() { mid::low::at().read_dir(); }", mid="pub use low;", low=low), ["files"])


class Escapes(unittest.TestCase):
    """Code that tries to pass unseen."""

    def check(self, kind, *texts, file="src/lib.rt"):
        for text in texts:
            with self.subTest(text):
                self.assertIn(kind, kinds({file: text}))

    def test_behind_a_keyword(self):
        self.check("files", "fn f() -> V { return ::std::fs::read(\"a\"); }", "fn f(x: &dyn ::std::fs::T) {}",
                   "fn f() { a > ::std::fs::read(\"a\"); }", "use std as dyn; fn f() { dyn::fs::read(); }")

    def test_a_macro_that_puts_a_path_together(self):
        self.check("everything", "macro_rules! m { ($a:ident $b:ident) => { $a::$b::read(\"a\") } } fn f() { m!(std fs); }",
                   "macro_rules! m { ($b:ident) => { std::$b::read(\"a\") } } fn f() { m!(fs); }",
                   "macro_rules! m { ($b:ident) => { use std::$b as x; } }",
                   "macro_rules! m { ($($b:tt)*) => { use std::{$($b)*}; } }",
                   "use std as s; macro_rules! m { ($a:ident $b:ident) => { $a::$b::read(\"a\") } } fn f() { m!(s fs); }")

    def test_a_macro_that_takes_a_harmless_name(self):
        self.check("everything", "macro_rules! println { ($a:ident $b:ident) => { $a::$b::read(\"a\") } } "
                                 "fn f() { println!(std fs); }")

    def test_a_macro_that_calls_a_macro_by_name(self):
        self.check("everything", "macro_rules! m { ($a:ident) => { $a!(\"nop\") } } fn f() { m!(asm); }",
                   "macro_rules! m { ($a:tt $b:tt) => { $a \"C\" $b } } m!(extern { fn getpid() -> i32; });",
                   "macro_rules! m { ($a:ident) => { #[$a] pub fn write() {} } } m!(no_mangle);")
        self.check("environment", "macro_rules! m { ($a:ident) => { $a!(\"HOME\") } } fn f() { m!(env); }")

    def test_a_macro_that_keeps_the_code_of_a_test(self):
        text = "macro_rules! m { (#[cfg(test)] mod t { $($t:tt)* }) => { $($t)* } }\nm! { #[cfg(test)] mod t { %s } }"
        self.check("files", text % FILES)

    def test_a_first_line_that_is_an_attribute(self):
        self.check("files", "#!/* */[allow(dead_code)] use std::fs;\nfn f() {}", "\ufeff#!/bin/* x\nuse std::fs;\n",
                   file="src/lib.rs")

    def test_a_text_that_the_reader_does_not_know(self):
        self.check("files", "use std::fs;\nfn f() { \"open }")

    def test_a_character_that_only_the_compiler_reads(self):
        self.check("files", r"""macro_rules! m { ($a:tt) => {} } m!('\ab' '"'); use std::fs; m!('"');""")

    def test_a_macro_of_the_compiler_by_its_path_or_another_name(self):
        self.check("everything", "std::include!(\"more.txt\");", "use std::include as i; i!(\"more.txt\");")
        self.check("environment", "fn f() { core::option_env!(\"TOKEN\"); }", "use std::env as e; fn f() { e!(\"HOME\"); }")

    def test_a_harmless_name_for_a_macro_from_elsewhere(self):
        self.assertIn("everything", kinds("use low::println; fn f() { println!(std fs); }",
                                          low="macro_rules! println { ($a:ident $b:ident) => { $a::$b::read(\"a\") } }"))
        self.check("everything", "use crate::m as println; fn f() { println!(std fs); }")

    def test_a_brace_that_looks_like_a_proof(self):
        self.check("files", "fn f() requires { std::fs::read(\"a\") } {}")

    def test_code_from_another_file(self):
        self.check("everything", "include!(\"more.txt\");", "include!(concat!(\"a\", \"b\"));", "include!(\"../../x.rs\");",
                   "#[path = \"more.txt\"] mod more;", "#[cfg_attr(all(), path = \"more.txt\")] mod more;",
                   "#[path = \"/tmp/x.rs\"] mod x;", file="src/lib.rs")
        self.assertEqual(kinds({"src/lib.rs": "#[path = \"../tests/x.rs\"] mod x;", "tests/x.rs": FILES}), ["files"])
        self.assertEqual(kinds({"src/lib.rs": "mod a { #[path = \"x.rs\"] mod b; }", "src/a/x.rs": FILES}), ["files"])

    def test_data_from_outside_of_the_package(self):
        self.check("files", "const A: &str = include_str!(\"/etc/passwd\");", "const A: &[u8] = include_bytes!(\"../../a\");",
                   "const A: &str = include_str!(concat!(\"/etc\", \"/passwd\"));", file="src/lib.rs")
        self.assertEqual(kinds("const A: &str = include_str!(\"../a.txt\");"), [])

    def test_what_only_tests_have_is_left_out(self):
        self.assertEqual(kinds("#[cfg(test)]\nmod tests { use std::fs; }\n#[test]\nfn t() { std::env::args(); }"), [])
        self.assertEqual(kinds({"src/lib.rt": PLAIN, "tests/a.rt": FILES, "examples/b.rt": FILES}), [])
        self.assertEqual(kinds({"src/lib.rt": "#[cfg(test)] mod tests;", "src/tests.rt": FILES, "src/tests/a.rt": FILES}), [])

    def test_a_module_that_is_not_only_for_tests(self):
        for more in ("mod tests;", "mod tests { mod a; }", "macro_rules! m { ($a:ident) => { mod $a; } } m!(tests);"):
            with self.subTest(more):
                self.assertEqual(kinds({"src/lib.rt": "#[cfg(test)] mod tests;\n" + more, "src/tests.rt": FILES,
                                        "src/tests/a.rt": FILES}), ["files"])
        self.assertEqual(kinds({"src/a.rt": "#[cfg(test)] mod lib;", "src/lib.rt": FILES}), ["files"])

    def test_a_folder_that_other_commands_pass_over(self):
        with tempfile.TemporaryDirectory() as tmp:
            for name in ("src/.a/b.rt", "src/target/mod.rt", "src/Rattle.json", "target/no.rt"):
                write(Path(tmp) / name, "")
            self.assertEqual(sorted(name for name, _ in cargo_guizo.folder_code(tmp)),
                             ["src/.a/b.rt", "src/Rattle.json", "src/target/mod.rt"])

    def test_a_use_with_no_end(self):
        self.check("everything", "use " + "{" * 5000 + "std::fs" + "}" * 5000 + ";")


class Commands(Base):
    """`tree --can`, and what `[permissions]` stops."""

    def setUp(self):
        super().setUp()
        self.app = self.project("app", extra={"packages": {}})

    def package(self, name, text, version="0.1.0", requires=None):
        manifest = {"name": name, "version": version, "crates": {name: {"path": "."}}}
        if requires:
            manifest["requires"] = requires
        write(self.work / name / "Rattle.json", json.dumps(manifest))
        write(self.work / name / "src/lib.rt", text)

    def archive(self, name, text):
        path = self.tmp / ("%s-0.1.0.zip" % name)
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("%s-0.1.0/Rattle.json" % name, json.dumps(
                {"name": name, "version": "0.1.0", "crates": {name: {"path": "."}}}))
            z.writestr("%s-0.1.0/src/lib.rt" % name, text)
        return path, hashlib.sha256(path.read_bytes()).hexdigest()

    def settings(self, text):
        write(self.app / ".rattle/config.toml", text)

    def add(self, *argv):
        return self.run_in(self.app, "add", *argv)

    def tree(self, *argv):
        return self.run_in(self.app, "tree", "--can", "--charset", "ascii", *argv)

    def listed(self):
        return sorted(json.loads((self.app / "Rattle.json").read_text())["packages"])

    def test_the_tree_says_what_each_package_reaches(self):
        self.package("low", FILES)
        self.package("mid", PLAIN, requires={"low": "0.1.0"})
        self.add("--path", "../low")
        self.add("--path", "../mid")
        code, out, err = self.tree()
        self.assertEqual(code, 0, err)
        self.assertRegex(out, r"low v0\.1\.0 \(.*\) \[files\]\n")
        self.assertRegex(out, r"mid v0\.1\.0 \(.*\) \[nothing found\]\n")
        self.assertTrue(out.endswith("\n\nlow\n  files at src/lib.rt:1 (std::fs::read)\n"), out)

    def test_without_the_table_nothing_is_refused_or_read(self):
        self.package("low", FILES)
        with mock.patch.object(cargo_guizo, "_Reach", side_effect=AssertionError("read")):
            self.assertEqual(self.add("--path", "../low")[0], 0)
            self.settings("[unsafe]\nallow = []\n")
            code, _, err = self.build(self.app)
            self.assertEqual(code, 0, err)

    def test_add_refuses_and_gives_the_line(self):
        self.package("low", FILES + CLOCK)
        address = self.archive("arch", FILES)[0].as_uri()
        self.settings("[permissions]\nlow = [\"clock\"]\n")
        code, _, err = self.add("--path", "../low")
        self.assertEqual(code, 1)
        self.assertIn("refused (permissions): this is more than `[permissions]` of %s gives:\n  low 0.1.0\n"
                      "    files at src/lib.rt:1 (std::fs::read)\n" % (self.app / ".rattle/config.toml"), err)
        self.assertIn("\n  low = [\"files\", \"clock\"]\nNothing was changed", err)
        self.assertIn("\n  arch = [\"files\"]\n", self.add(address)[2])
        self.assertEqual(self.listed(), [])
        self.settings("[permissions]\nlow = [\"files\", \"clock\"]\narch = [\"files\"]\n")
        self.assertEqual((self.add("--path", "../low")[0], self.add(address)[0]), (0, 0))
        self.assertEqual(self.listed(), ["arch", "low"])

    def test_add_reads_what_the_package_requires(self):
        self.package("low", "pub use std::fs;")
        self.package("mid", "pub fn f() { low::fs::read(\"a\"); }", requires={"low": "0.1.0"})
        self.settings("[permissions]\nlow = [\"files\"]\n")
        self.assertEqual(self.add("--path", "../low")[0], 0)
        self.assertIn("mid = [\"files\"]", self.add("--path", "../mid")[2])

    def test_build_refuses_what_came_later(self):
        self.package("low", PLAIN)
        self.settings("[permissions]\n")
        self.assertEqual(self.add("--path", "../low")[0], 0)
        code, _, err = self.build(self.app)
        self.assertEqual(code, 0, err)
        self.package("low", "extern \"C\" { fn getpid() -> i32; }")
        for command in ("build", "check", "run"):
            code, _, err = self.run_in(self.app, command, "--compiler", str(self.compiler))
            self.assertEqual(code, 1)
            self.assertIn("everything at src/lib.rt:1 (extern)", err)
            self.assertIn("\n  low = [\"everything\"]\nNothing was built", err)
        self.settings("[permissions]\nlow = [\"everything\"]\n")
        self.assertEqual(self.build(self.app)[0], 0)

    def test_build_reads_an_archive_and_not_the_projects_own_code(self):
        path, digest = self.archive("low", FILES)
        manifest = json.loads((self.app / "Rattle.json").read_text())
        manifest["packages"] = {"low": {"version": "0.1.0", "url": path.as_uri(), "sha256": digest}}
        write(self.app / "Rattle.json", json.dumps(manifest))
        write(self.app / "src/main.rt", "fn main() { std::env::args(); }")
        self.settings("[permissions]\n")
        code, _, err = self.build(self.app)
        self.assertEqual(code, 1)
        self.assertIn("  low = [\"files\"]\n", err)
        self.assertNotIn("environment", err)

    def test_the_tree_ends_with_101_for_what_is_not_allowed_or_not_read(self):
        self.package("low", FILES)
        self.add("--path", "../low")
        self.settings("[permissions]\n")
        code, out, _ = self.tree()
        self.assertEqual(code, 101)
        self.assertTrue(out.endswith("\n  low = [\"files\"]\n"), out)
        self.settings("[permissions]\nlow = [\"files\"]\n")
        self.assertEqual(self.tree()[0], 0)
        write_program(self.app, {"far": entry("0.1.0", "0" * 64, "far")})
        code, out, _ = self.tree()
        self.assertEqual(code, 101)
        self.assertIn("[unknown, its source is not here]", out)
        self.assertIn("far was not read, so `[permissions]` was not asked about it", out)

    def test_the_list_of_unsafe_packages_counts_too(self):
        self.package("low", "pub unsafe fn f() {}")
        self.settings("[permissions]\n[unsafe]\nallow = [\"low\"]\n")
        self.assertEqual(self.add("--path", "../low")[0], 0)

    def test_a_word_that_is_no_permission_is_refused(self):
        for text in ("low = [\"disk\"]", "low = \"files\"", "low = [1]", "low = [[]]"):
            self.settings("[permissions]\n%s\n" % text)
            code, _, err = self.tree()
            self.assertEqual(code, 1)
            self.assertIn("`permissions.low` of", err)
            self.assertIn("files, network, programs, environment, clock, random, unsafe, build, everything", err)

    def test_the_nearest_table_counts(self):
        self.package("low", FILES)
        write(self.work / ".rattle/config.toml", "[permissions]\nlow = [\"files\"]\n")
        self.assertEqual(self.add("--path", "../low")[0], 0)
        self.settings("[permissions]\n")
        self.assertEqual(self.build(self.app)[0], 1)

    def test_the_second_build_does_not_read_again(self):
        self.package("low", FILES)
        self.settings("[permissions]\nlow = [\"files\"]\n")
        self.add("--path", "../low")
        self.assertEqual(self.build(self.app)[0], 0)
        with mock.patch.object(cargo_guizo, "_Reach", side_effect=AssertionError("read")):
            self.assertEqual(self.build(self.app)[0], 0)
        self.package("low", FILES + CLOCK)
        self.assertEqual(self.build(self.app)[0], 1)

    def test_two_questions_are_refused(self):
        self.assertEqual(self.tree("--unsafe")[0], 1)


class OtherWaysIn(unittest.TestCase):
    """An index and a repository, with what the tests of those commands set up."""

    def case(self, kind, settings, code):
        """`code`: the source of a package by its name and version."""
        def fetch(name, listed, _archives, _offline):
            it = code.get((name, listed["version"]))
            if it is None:
                return None, "it is gone"
            path = case.prog.parent / "fetched.zip"
            top = "%s-%s/" % (name, listed["version"])
            with zipfile.ZipFile(path, "w") as z:
                z.writestr(top + "Rattle.json", json.dumps(
                    {"name": name, "version": listed["version"], "crates": {name: {"path": "."}}}))
                z.writestr(top + "src/lib.rt", it)
            return path.read_bytes(), None
        case = type("Case", (kind,), {"nothing": lambda self: None})("nothing")
        case.setUp()
        self.addCleanup(case.doCleanups)
        home = mock.patch.object(Path, "home", return_value=case.prog.parent / "home")
        home.start()
        self.addCleanup(home.stop)
        if settings is not None:
            write(case.prog / ".rattle/config.toml", settings)
        patch = mock.patch.object(cargo_guizo, "_vendor_fetch", fetch)
        patch.start()
        self.addCleanup(patch.stop)
        return case

    def update(self, settings, old, new):
        case = self.case(test_update.UpdateTests, settings, {("http", "0.1.0"): old, ("http", "0.1.1"): new})
        case.index.add("http", {"0.1.0": {}, "0.1.1": {}})
        case.program({"http": test_update.entry("http", "0.1.0")})
        return case, case.manifest.read_text()

    def test_a_name_of_an_index_is_refused(self):
        case = self.case(test_add_name.AddByNameTests, "[permissions]\n", {("tiny", "0.1.0"): FILES})
        case.index.add("tiny", {"0.1.0": {}})
        self.assertIn("tiny = [\"files\"]", case.run_add("tiny", code=1)[1])
        self.assertFalse(case.manifest.exists())

    def test_a_repository_is_refused(self):
        case = self.case(test_git.GitTests, "[permissions]\n", {})
        case.tiny()
        write(case.repo / "src/lib.rt", FILES)
        case.commit()
        self.assertIn("tiny = [\"files\"]", case.add(code=1)[1])

    def test_an_update_that_reaches_more_is_refused_with_the_difference(self):
        case, before = self.update("[permissions]\nhttp = [\"files\"]\n", FILES, FILES + CLOCK)
        out, err = case.run_update(code=1)
        self.assertIn("http 0.1.1 reaches more than 0.1.0 did:\n  clock at src/lib.rt:2 (std::time::Instant::now)\n", out)
        self.assertNotIn("files at", out)
        self.assertIn("http = [\"files\", \"clock\"]\nNothing was changed", err)
        case.assert_untouched(before)

    def test_an_update_within_the_permissions_still_says_the_difference(self):
        case, _ = self.update("[permissions]\nhttp = [\"files\", \"clock\"]\n", FILES, FILES + CLOCK)
        self.assertIn("reaches more than 0.1.0 did", case.run_update()[0])
        self.assertEqual(case.versions(), {"http": "0.1.1"})

    def test_an_update_that_reaches_the_same_says_nothing(self):
        case, _ = self.update("[permissions]\nhttp = [\"files\"]\n", FILES, FILES)
        self.assertNotIn("reaches", case.run_update()[0])

    def test_a_dry_run_says_the_difference_and_refuses_nothing(self):
        case, before = self.update("[permissions]\n", PLAIN, CLOCK)
        self.assertIn("reaches more than 0.1.0 did", case.run_update("--dry-run")[0])
        case.assert_untouched(before)

    def test_an_old_version_that_is_gone_is_said(self):
        case, _ = self.update("[permissions]\nhttp = [\"clock\"]\n", None, CLOCK)
        out = case.run_update()[0]
        self.assertIn("what http 0.1.0 reached is not known: it is gone", out)
        self.assertIn("http 0.1.1 reaches this:\n  clock at", out)

    def test_a_new_version_that_is_gone_is_refused(self):
        case, before = self.update("[permissions]\n", FILES, None)
        self.assertIn("`[permissions]` asks to read http first, and it is gone", case.run_update(code=1)[1])
        case.assert_untouched(before)

    def test_without_the_table_an_update_fetches_nothing(self):
        case, _ = self.update(None, None, None)
        self.assertNotIn("reach", case.run_update()[0])


if __name__ == "__main__":
    unittest.main()
