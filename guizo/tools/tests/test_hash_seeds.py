# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

import importlib.util
import tempfile
import unittest
from pathlib import Path

GUIZO = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("hash_seeds", GUIZO / "ci/hash_seeds.py")
hash_seeds = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(hash_seeds)


class HashSeedsTest(unittest.TestCase):
    def found(self, text, name="a/src/lib.rs"):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / name
            path.parent.mkdir(parents=True)
            path.write_text(text, encoding="utf-8")
            return hash_seeds.found(Path(folder))

    def test_a_default_seed_is_refused(self):
        for made in ("HashMap::new()", "HashSet::default()", "HashMap::<String, u8>::new()",
                     "std::collections::HashSet::with_capacity(4)", "HashMap::from([(1, 2)])",
                     "it.collect::<HashSet<_>>()"):
            self.assertEqual(len(self.found(f"let a = {made};\n")), 1, made)

    def test_a_named_hasher_or_a_reason_passes(self):
        for text in ("let a = HashMap::with_hasher(RandomState::new());\n",
                     "let a = HashMap::new(); // fixed seed: the keys are ours\n",
                     "// fixed seed: the keys are ours\nlet a = HashMap::new();\n",
                     "// A `HashMap::new()` in words.\nlet a = BTreeMap::new();\n"):
            self.assertEqual(self.found(text), [], text)

    def test_any_comment_is_not_a_reason(self):
        self.assertEqual(len(self.found("// The table.\nlet a = HashMap::new();\n")), 1)
        self.assertEqual(len(self.found("let a = 1; // fixed seed: of another line\nlet b = HashMap::new();\n")), 1)

    def test_tests_are_passed_over(self):
        for name in ("a/src/tests.rs", "a/src/tests/b.rs", "a/src/migrate_tests.rs"):
            self.assertEqual(self.found("let a = HashMap::new();\n", name), [], name)

    def test_the_stack_has_none(self):
        self.assertEqual(hash_seeds.found(), [])


if __name__ == "__main__":
    unittest.main()
