# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""guizo/stack/record.py takes a run whose missing tests have their reason, and no other. And the workflow `stack`
runs again when a script that it runs changes.

Run: python3 -m unittest tests.test_stack_record -v
"""

from __future__ import annotations

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
spec = importlib.util.spec_from_file_location("stack_record", ROOT / "guizo/stack/record.py")
record = importlib.util.module_from_spec(spec)
spec.loader.exec_module(record)

SOURCES = {
    "guizo/stack/crates.txt": "a:a:\nfree:free:\n",
    "guizo/stack/a/src/lib.rs": "#[cfg(test)]\nmod tests;\n",
    "guizo/stack/a/src/tests.rs": """#[cfg(panic = "unwind")]
mod caught;

#[test]
fn plain() {}

#[cfg(panic = "unwind")]
#[test]
fn catches() {}

#[test]
fn lost() {}
""",
    "guizo/stack/a/src/tests/caught.rs": "#[test]\nfn one() {}\n",
    "guizo/toolchain/released.toml": 'record = "r.json"\n',
    "guizo/measurements/r.json": json.dumps({"build_info": {"version": "v1", "compiler_sha256": "0"}}),
}
RUN = {"conclusion": "success", "createdAt": "", "databaseId": 1, "event": "", "headBranch": "", "headSha": "c",
       "url": "", "workflowName": "stack"}
BOTH = ["ok a::tests::plain", "ignored a::tests::slow"]
ONLY = ["ok a::tests::catches", "ok a::tests::caught::one"]


def git(*arguments: str) -> str:
    if arguments[0] == "rev-parse":
        return "tree\n"
    path = arguments[1].partition(":")[2]
    if path not in SOURCES:
        raise record.subprocess.CalledProcessError(128, "git")
    return SOURCES[path]


class RecordTest(unittest.TestCase):
    def run_of(self, guizo: list[str], rust: list[str], free: tuple[str, str] = ("none", "0"), called: str = "") -> dict:
        with tempfile.TemporaryDirectory() as work:
            out = Path(work, "out")
            (out / "log").mkdir(parents=True)
            (out / "problems.txt").write_text("", encoding="utf-8")
            (out / "summary.md").write_text("Compiler: v1. The other one: rustc 1.0 (x).\n", encoding="utf-8")
            rows = ["crate\tcompiler\tlibrary\ttests\tpassed\tfailed\tignored\tfirst error"]
            for kind, lines in (("guizo", guizo), ("rust", rust)):
                (out / "log" / f"a.{kind}.results").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")
                passed, ignored = (sum(line.startswith(word) for line in lines) for word in ("ok ", "ignored "))
                rows.append(f"a\t{kind}\tbuilt\tran\t{passed}\t0\t{ignored}\t")
            # stack.sh leaves the counts of a library with no list of tests empty.
            rows += [f"free\tguizo\tbuilt\t{free[0]}\t\t\t\t", f"free\trust\tbuilt\tran\t{free[1]}\t0\t0\t"]
            (out / "log" / "free.rust.results").write_text(
                "".join(f"ok free::t{n}\n" for n in range(int(free[1]))), encoding="utf-8")
            if called:
                (out / "rust-caller.results").write_text(called, encoding="utf-8")
            (out / "results.tsv").write_text("\n".join(rows) + "\n", encoding="utf-8")
            with mock.patch.object(record, "git", git):
                return record.record(Path(work), RUN)

    def refused(self, words: str, *arguments, **more) -> None:
        with self.assertRaises((record.Unfit, OSError)) as caught:
            self.run_of(*arguments, **more)
        self.assertIn(words, str(caught.exception))

    def test_absences_with_a_reason_are_taken_and_ignored_is_not_passed(self):
        made = self.run_of(BOTH, BOTH + ONLY)
        self.assertEqual(made["passed"], ["a::tests::plain"])
        self.assertEqual(made["ignored"], ["a::tests::slow"])
        self.assertEqual(made["passed_only_with_rustc"], ["a::tests::catches", "a::tests::caught::one"])
        self.assertEqual(made["libraries"]["free"], {"with_guizo": 0, "with_rustc": 0})

    def test_one_absence_more_is_refused(self):
        self.refused("a::tests::lost did not run with Guizo", BOTH, BOTH + ONLY + ["ok a::tests::lost"])
        self.refused("is ignored with one compiler only", BOTH + ["ignored a::tests::lost"], BOTH)

    def test_a_library_with_no_test_with_guizo_has_none_with_rustc(self):
        self.refused("free.guizo.results", BOTH, BOTH, free=("none", "1"))

    def test_the_test_of_the_program_in_rust_is_recorded_and_its_absence_refused(self):
        name = "rust_caller::a_program_in_rust_calls_a_library_made_with_guizo"
        with mock.patch.dict(SOURCES, {"guizo/ci/rust-caller.sh": ""}):
            self.refused("rust-caller.results", BOTH, BOTH + ONLY)
            made = self.run_of(BOTH, BOTH + ONLY, called=f"ok {name}\n")
        self.assertEqual(made["passed"], ["a::tests::plain", name])


class WorkflowTest(unittest.TestCase):
    def test_each_script_of_guizo_ci_that_stack_runs_starts_it_when_it_changes(self):
        workflow = (ROOT / ".github/workflows/stack.yml").read_text(encoding="utf-8")
        programs = (ROOT / "guizo/ci/stack-programs.sh").read_text(encoding="utf-8")
        self.assertIn('"$here/one-source.sh"', programs)
        self.assertIn('- "guizo/ci/one-source.sh"', workflow)


if __name__ == "__main__":
    unittest.main()
