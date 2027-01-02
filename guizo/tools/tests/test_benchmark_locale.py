# Copyright 2026 Bhavay Garg
# SPDX-License-Identifier: Apache-2.0

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path


class BenchmarkLocale(unittest.TestCase):
    def test_machine_summary_has_the_label_used_by_the_report(self):
        runner = Path(__file__).resolve().parents[3] / "rattle/examples/zlib/benchmark/run.sh"
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            shutil.copyfile(runner, folder / "run.sh")
            (folder / "sources.txt").write_text("https://example.org/fixture\n", encoding="utf-8")
            work = folder / "work"
            (work / "downloads").mkdir(parents=True)
            (work / "downloads/fixture").touch()
            for step in ("unpack.sh", "corpus.js", "build.sh"):
                (work / f"{step}.done").touch()
            programs = folder / "drivers"
            programs.mkdir()
            for variant in ("lean-zip", "faster", "assembly"):
                (programs / f"rattle-{variant}").touch()

            commands = folder / "bin"
            commands.mkdir()
            stand_in = commands / "stand-in"
            stand_in.write_text(
                '''#!/bin/sh
case ${0##*/} in
  lscpu)
    if [ "${1:-}" = --extended ]; then printf 'extended locale: %s\n' "$LC_ALL"
    elif [ "$LC_ALL" = C ]; then echo 'Model name: Fixture CPU'
    else echo 'Modellname: Fixture CPU'; fi ;;
  grep)
    if [ "${2:-}" = /proc/cpuinfo ]; then echo 'cpu MHz: 1'
    else exec "$REAL_GREP" "$@"; fi ;;
  cat|head|getconf|sha256sum) ;;
  *) exit 1 ;;
esac
''',
                encoding="utf-8",
            )
            stand_in.chmod(0o755)
            for command in ("lscpu", "grep", "cat", "head", "getconf", "sha256sum", "bzip2", "curl", "taskset"):
                (commands / command).symlink_to(stand_in)

            env = {
                "LC_ALL": "de_DE.UTF-8",
                "PATH": f"{commands}{os.pathsep}{os.environ['PATH']}",
                "PROGRAMS": str(programs),
                "REAL_GREP": shutil.which("grep"),
                "RUN_UNDER": shutil.which("true"),
            }
            result = subprocess.run(["bash", folder / "run.sh", work], env=env, capture_output=True, text=True, timeout=20)
            self.assertEqual(result.returncode, 0, result.stderr)
            facts = (work / "results/machine.txt").read_text(encoding="utf-8")
            self.assertRegex(facts, r"(?m)^Model name: +Fixture CPU$")
            self.assertIn("extended locale: de_DE.UTF-8", facts)


if __name__ == "__main__":
    unittest.main()
