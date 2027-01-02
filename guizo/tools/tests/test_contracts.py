# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of the count of contracts, and the floor of the library's own."""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "guizo/tools"))

from guizo_tools import contracts  # noqa: E402

TEXT = """impl<T> Of<T> {
    pub fn promised(&self) -> T
        ensures found { result ≡ self }
    {
        body()
    }

    pub fn asks_only(&self) -> T
        requires { self ≡ self }
    {
        assert_that(|| ensures());
    }

    pub const fn in_a_line(self) -> T { self }

    fn not_public(self)
        ensures { True }
    {
    }

    pub fn after(
        self,
    ) {
    }
}
"""


class ContractsTest(unittest.TestCase):
    def test_a_function_counts_by_its_header_alone(self):
        found = contracts.headers(TEXT)
        self.assertEqual([bool(contracts.PROMISE.search(it)) for it in found], [True, False, False, False])

    def test_the_tests_and_what_is_not_proved_are_left_out(self):
        with tempfile.TemporaryDirectory() as folder:
            library = Path(folder) / contracts.LIBRARY
            for name in ("core/src/one.rt", "core/tests/two.rt", "unproved/three/src/lib.rt", "third_party/some/core/src/lib.rt"):
                (library / name).parent.mkdir(parents=True, exist_ok=True)
                (library / name).write_text(TEXT, encoding="utf-8")
            self.assertEqual(contracts.count(Path(folder)), [("core", 1, 4), ("third_party/some/core", 1, 4)])

    def test_more_than_half_of_the_library_has_one(self):
        """guizo/registry/features.toml says so."""
        every = contracts.total(contracts.count(ROOT))
        self.assertGreater(every.functions, 5000)
        self.assertGreater(2 * every.promised, every.functions)


if __name__ == "__main__":
    unittest.main()
