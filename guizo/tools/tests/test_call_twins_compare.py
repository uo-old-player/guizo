# SPDX-License-Identifier: Apache-2.0

"""The call-twins comparison must report declarations that disappear."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

COMPARE = Path(__file__).resolve().parents[3] / "antt/tools/call-twins/compare.py"


class CallTwinsCompare(unittest.TestCase):
    def test_missing_declaration(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            text = root / "Probe.antt"
            kept = "Probe.antt\tkept\tadmitted\t\t10\t5\thash\t\t0\n"
            removed = "Probe.antt\tremoved\tadmitted\t\t10\t5\thash\t\t0\n"
            (root / "before.tsv").write_text(kept + removed, encoding="utf-8")
            for name, source, after, code, expected in (
                ("missing finished declaration", "def kept : Type", kept, 1, "('Probe:removed', 'missing')"),
                ("missing declaration in a sketch", "def kept : ?", kept, 0, "sketches that no longer stand 1"),
                ("unchanged report", "def kept : Type", kept + removed, 0, "LOST (finished texts) 0"),
            ):
                with self.subTest(name=name):
                    text.write_text(source, encoding="utf-8")
                    (root / "after.tsv").write_text(after, encoding="utf-8")
                    result = subprocess.run(
                        [sys.executable, str(COMPARE), "before.tsv", "after.tsv"],
                        cwd=root,
                        capture_output=True,
                        text=True,
                    )
                    self.assertEqual(result.returncode, code, result.stderr or result.stdout)
                    self.assertIn(expected, result.stdout)
