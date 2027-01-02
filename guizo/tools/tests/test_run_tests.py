# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""rattle/bazel/run_tests.sh runs every test of its list, and the last one too where no line break follows it.

The case is by THEMANnt, who wrote it with the correction for Open Rattle.
"""

from __future__ import annotations

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

RUNNER = Path(__file__).resolve().parents[3] / "rattle/bazel/run_tests.sh"


@unittest.skipUnless(shutil.which("bash") and shutil.which("timeout"), "needs bash and timeout")
class TestList(unittest.TestCase):
    def test_a_last_test_that_fails_is_seen_with_a_line_break_and_without(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            harness = folder / "harness.sh"
            harness.write_bytes(b'#!/bin/bash\nif [ "$1" = 1 ]; then exit 50; fi\nexit 51\n')
            harness.chmod(0o755)
            for ending in (b"", b"\n"):
                with self.subTest(ending=ending):
                    (folder / "cases").write_bytes(b"1 first\n2 last" + ending)
                    run = subprocess.run(
                        ["bash", RUNNER.as_posix(), "./harness.sh", "./harness.sh", "cases"],
                        cwd=work, capture_output=True, text=True, timeout=60, check=False,
                    )
                    self.assertEqual(run.returncode, 1, run.stderr)
                    self.assertIn("FAILED  last: returned an error", run.stdout)
                    self.assertIn("1 passed, 1 failed", run.stdout)

    def test_status_50_passes_only_where_the_test_returned(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            # The second argument names the file that a harness creates once its test returns.
            (folder / "harness.sh").write_bytes(b'#!/bin/bash\nif [ "$1" = 1 ]; then : > "$2"; fi\nexit 50\n')
            (folder / "io.sh").write_bytes(b"#!/bin/bash\nexit 52\n")
            for name in ("harness.sh", "io.sh"):
                (folder / name).chmod(0o755)
            (folder / "cases").write_bytes(b"1 returns\n2 exits\n")
            run = subprocess.run(
                ["bash", RUNNER.as_posix(), "./harness.sh", "./io.sh", "cases"],
                cwd=work, capture_output=True, text=True, timeout=60, check=False,
            )
            self.assertEqual(run.returncode, 1, run.stderr)
            self.assertIn("ok      returns", run.stdout)
            self.assertIn("FAILED  exits: status 50", run.stdout)
            self.assertIn("1 passed, 1 failed", run.stdout)


if __name__ == "__main__":
    unittest.main()
