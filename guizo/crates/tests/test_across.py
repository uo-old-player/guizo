# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Tests of across.py, which writes the two halves of a crate that `rustc` builds. No compiler is needed: the
project `bridge` beside this file is what shows that the halves work.

Run: python3 -m unittest discover -s guizo/crates/tests
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import across  # noqa: E402


def halves(text, **markers):
    return across.halves("shelf", "shelf_side", text, markers)


class Offered(unittest.TestCase):
    def test_numbers_and_slices_go_over_as_they_are(self):
        program, library, _ = halves("pub fn sum(of: &[f64], twice: bool) -> f64 { 0.0 }")
        self.assertIn("pub safe fn fn_sum(of: &[f64], twice: bool) -> f64;", program)
        self.assertIn("pub fn sum(of: &[f64], twice: bool) -> f64 {\n    raw::fn_sum(of, twice)\n}", program)
        self.assertIn("shelf::sum(of, twice)", library)

    def test_a_type_with_a_private_field_stays_and_one_without_is_copied(self):
        program, _, _ = halves("pub struct Shelf { base: u8 }\n/// A book.\n#[derive(Clone, Serialize)]\n"
                            "pub struct Book { pub title: String }")
        self.assertIn("pub struct Shelf(raw::RawShelf);", program)
        self.assertIn("/// A book.\n#[derive(Clone)]\npub struct Book {\n    pub title: String,\n}", program)

    def test_a_struct_with_a_field_that_cannot_go_over_stays(self):
        program, _, _ = halves("pub struct Two { pub one: Vec<Rc<u8>> }\npub fn two() -> Two { todo!() }")
        self.assertIn("pub struct Two(raw::RawTwo);", program)

    def test_threads_are_as_the_manifest_says(self):
        text = "pub struct Shelf { base: u8 }"
        self.assertIn("pub type RawShelf: Drop;", halves(text)[0])
        self.assertIn("pub type RawShelf: Drop + Send;", halves(text, send=["Shelf"])[0])

    def test_what_is_private_or_in_a_comment_or_a_text_is_not_offered(self):
        program, _, _ = halves('/* pub fn a() {} */ fn b() { "pub fn c() {}"; }\npub(crate) fn d() {}\n'
                            "// pub fn e() {}\nconst F: char = '{';\npub fn g() {}")
        self.assertEqual([line.split("(")[0] for line in program.splitlines() if line.startswith("pub fn ")], ["pub fn g"])

    def test_paths_and_maps_bring_their_names(self):
        program, library, _ = halves("pub fn of(at: &Path) -> BTreeMap<String, Duration> { todo!() }")
        for name in ("std::path::Path", "std::collections::BTreeMap", "std::time::Duration"):
            self.assertIn("use %s;\n" % name, program)
            self.assertIn("use %s;\n" % name, library)


class Refused(unittest.TestCase):
    def refused(self, text, why):
        self.assertIn(why, "\n".join(halves(text + "\npub fn kept() {}")[2]))
        self.assertIn("pub fn kept()", halves(text + "\npub fn kept() {}")[0])  # the others go over

    def test_each_thing_that_cannot_go_over_is_named(self):
        for text, why in (
                ("pub fn f<T>(x: T) {}", "`pub fn f<T>(x: T)`: a function that is generic"),
                ("pub async fn f() {}", "`async`"),
                ("pub fn f(x: impl Fn()) {}", "impl"),
                ("pub fn f(x: &mut Vec<u8>) {}", "`&mut`"),
                ("pub fn f(x: Rc<u8>) {}", "the type `Rc<u8>`"),
                ("pub fn f() -> &'static str { \"\" }", "the type `&str`"),
                ("#[cfg(unix)]\npub fn f() {}", "`cfg`"),
                ("pub mod inner { pub fn f() {} }", "`pub mod inner`"),
                ("pub struct Of<T>(T);", "a type with parameters"),
                ("pub const NAME: &str = \"a\";", "a constant that isn't a plain number")):
            with self.subTest(text):
                self.refused(text, why)

    def test_all_of_them_are_named_at_once(self):
        self.refused("pub async fn one() {}\npub fn two(x: Rc<u8>) {}", "`pub fn two(x: Rc<u8>)`")
        self.refused("pub async fn one() {}\npub fn two(x: Rc<u8>) {}", "`pub async fn one()`")


if __name__ == "__main__":
    unittest.main()
