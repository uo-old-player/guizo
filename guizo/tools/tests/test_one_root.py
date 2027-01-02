# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""A program of rattle/ has one root. Bazel refuses a folder with both `main.rs` and `main.rt`, and then plans no test at all."""

import unittest
from pathlib import Path

RATTLE = Path(__file__).resolve().parents[3] / "rattle"


class OneRoot(unittest.TestCase):
    def test_no_source_stands_there_twice(self):
        for build in RATTLE.rglob("BUILD.bazel"):
            for name in ("main", "lib"):
                both = [build.parent / "src" / f"{name}.{end}" for end in ("rs", "rt")]
                self.assertFalse(all(it.is_file() for it in both), f"{build.parent}: both {both[0].name} and {both[1].name}")


if __name__ == "__main__":
    unittest.main()
