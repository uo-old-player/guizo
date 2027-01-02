# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Tests of how from-cargo reads which macros a crate has, from the text of its root. No compiler is needed.

Run: python3 -m unittest discover -s guizo/crates/tests
"""
import importlib.machinery
import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

FROM_CARGO = Path(__file__).resolve().parents[1] / "from-cargo"
sys.path.insert(0, str(FROM_CARGO.parent))
sys.dont_write_bytecode = True
loader = importlib.machinery.SourceFileLoader("from_cargo", str(FROM_CARGO))
from_cargo = importlib.util.module_from_spec(importlib.util.spec_from_loader("from_cargo", loader))
loader.exec_module(from_cargo)


def macros(text):
    with tempfile.TemporaryDirectory() as folder:
        root = Path(folder) / "lib.rs"
        root.write_text(text, encoding="utf-8")
        kinds = ["proc-macro"]
        return from_cargo.macros_in({"name": "m", "targets": [{"name": "m", "kind": kinds, "crate_types": kinds, "src_path": str(root)}]})


class Macros(unittest.TestCase):
    def test_the_three_kinds_are_read(self):
        self.assertEqual(macros("#[proc_macro]\npub fn one(i: T) -> T {}\n#[proc_macro_attribute]\npub fn two(a: T, i: T) -> T {}\n"
                                "#[proc_macro_derive(\n    Three,\n    attributes(three, other)\n)]\npub fn four(i: T) -> T {}"),
                         [("function", "one", [], "one"), ("attribute", "two", [], "two"), ("derive", "Three", ["three", "other"], "four")])

    def test_a_comment_that_shows_one_is_none(self):
        self.assertEqual(macros('//! #[proc_macro_derive(...)]\n/* #[proc_macro] pub fn no() */\nconst A: &str = "// no";\n#[proc_macro]\npub fn one() {}'),
                         [("function", "one", [], "one")])

    def test_a_crate_can_write_its_derives_with_a_macro(self):
        rules = ("macro_rules! derive {\n    ($(#[$attr:meta])* $trait:ident => $outer:ident => $inner:path) => {\n        $(#[$attr])*\n"
                 "        #[proc_macro_derive($trait, attributes(kept))]\n        pub fn $outer(ts: T) -> T { $inner(ts) }\n    };\n}\n")
        self.assertEqual(macros(rules + "derive!(One => derive_one => a::one);\nderive!(#[doc(hidden)] Two => derive_two => two);\n"),
                         [("derive", "One", ["kept"], "derive_one"), ("derive", "Two", ["kept"], "derive_two")])

    def test_the_attributes_can_come_from_the_call(self):
        rules = ("macro_rules! make(\n    ($path:ident $(:: $rest:ident)*, $trait_:ident, $name: ident $(,$attribute:ident)* $(,)?) => {\n"
                 "        #[proc_macro_derive($trait_, attributes($($attribute),*))]\n        pub fn $name(i: T) -> T { $path$(:: $rest)*::go(i) }\n    }\n);\n")
        self.assertEqual(macros(rules + "make!(ops::add, Add, add_derive, add);\nmake!(\n    r#as::r#mut,\n    AsMut,\n    as_mut,\n    one,\n    two,\n);\nmake!(eq, Eq, eq_derive);"),
                         [("derive", "Add", ["add"], "add_derive"), ("derive", "AsMut", ["one", "two"], "as_mut"), ("derive", "Eq", [], "eq_derive")])

    def test_a_macro_for_the_tests_of_its_crate_is_left_out(self):
        self.assertEqual(macros("#[cfg(coverage_nightly)]\n#[coverage(off)]\n#[proc_macro]\n#[doc(hidden)]\npub fn no(i: T) -> T {}\n"
                                "#[proc_macro]\n#[cfg(doctest)]\npub fn nor(i: T) -> T {}\n#[proc_macro]\npub fn one(i: T) -> T {}"),
                         [("function", "one", [], "one")])

    def test_what_cannot_be_read_is_said(self):
        with self.assertRaises(SystemExit) as said:
            macros("macro_rules! make { ($a:ident) => { #[proc_macro_derive($a)] pub fn go(i: T) -> T {} } }\nmake!(one two);")
        self.assertIn("make!(one two)", str(said.exception))


class Names(unittest.TestCase):
    def test_a_raw_name_stays_raw_only_for_a_keyword(self):
        self.assertEqual(from_cargo.with_plain_names('let r#name = r#type; f(r#"r#name"#, r"r#a"); // r#name\nlet r#ghost = br#"x"#;'),
                         'let name = r#type; f(r#"r#name"#, r"r#a"); // r#name\nlet r#ghost = br#"x"#;')


class Files(unittest.TestCase):
    def test_a_file_of_the_crate_is_put_where_it_is_included(self):
        with tempfile.TemporaryDirectory() as folder:
            src = Path(folder) / "src"
            (src / "deep").mkdir(parents=True)
            (src / "made.rs").write_text('const A: u8 = 1;\ninclude!("deep/more.rs");\n', encoding="utf-8")
            (src / "deep/one.rs").write_text("const C: u8 = 3;", encoding="utf-8")
            (src / "deep/more.rs").write_text('include!("../made.rs");\nconst B: u8 = 2;\n', encoding="utf-8")
            text = '#[cfg(not(x))]\ninclude!("deep/one.rs");\ninclude!("made.rs");\ninclude!("gone.rs");\nlet a = include!("made.rs");\n'
            self.assertEqual(from_cargo.with_files_of_its_own(text, src / "lib.rs", Path(folder)),
                             "macro_rules! included_deep_one_rs { () => {\nconst C: u8 = 3;\n} }\n#[cfg(not(x))]\nincluded_deep_one_rs!{}\n"
                             'const A: u8 = 1;\ninclude!("../made.rs");\nconst B: u8 = 2;\n\n\n'
                             'include!("gone.rs");\nlet a = include!("made.rs");\n')

    def test_a_file_of_the_build_script_that_was_not_written_is_left_out(self):
        with tempfile.TemporaryDirectory() as folder:
            text = '#[cfg(x)]\ninclude!(concat!(env!("OUT_DIR"), "/made.rs"));\nfn a() {}\n'
            self.assertEqual(from_cargo.with_includes(text, Path(folder)), "#[cfg(x)]\nconst _: () = ();\nfn a() {}\n")


if __name__ == "__main__":
    unittest.main()
