# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""What antt/mathlib/tools/check.py asks a proof for. The drafts are written here, and no antt runs:
the steps that would call it are replaced."""

import contextlib
import importlib.util
import io
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

CHECK = Path(__file__).resolve().parents[3] / "antt/mathlib/tools/check.py"


def load():
    spec = importlib.util.spec_from_file_location("mathlib_check", CHECK)
    module = importlib.util.module_from_spec(spec)
    # A cache beside check.py would be a file of Rattle that no register has, and `run.py check` refuses one.
    with (mock.patch.dict(os.environ, {"JOBS": "1"}), mock.patch("sys.argv", ["check.py"]),
          mock.patch("sys.dont_write_bytecode", True)):
        spec.loader.exec_module(module)
    return module


class Serial:
    def __init__(self, jobs):
        pass

    def __enter__(self):
        return self

    def __exit__(self, *error):
        return False

    def map(self, function, items):
        return [function(x) for x in items]


class Asked(unittest.TestCase):
    """A theorem over Sort u has a second copy, for u = 0. Both are asked for."""

    # The name that the translator gives each declaration, and Lean's name.
    PLAIN = ("claim", "claim")
    AT_PROP = ("claim_at_prop", "claim")
    ROWS = [("claim", "claim", "claim"), ("claim", "claim@u", "claim_at_prop")]

    def verdict(self, drafts, rows, refused=()):
        check = load()
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        work = Path(folder.name)
        (work / "out/draft").mkdir(parents=True)
        lines = [{"module": "M"}] + [
            {"name": name, "lean": lean, "kind": "theorem", "sig": "s", "body": "b", "uses": [], "term_uses": []}
            for name, lean in drafts
        ]
        (work / "out/draft/M.jsonl").write_text("".join(json.dumps(x) + "\n" for x in lines), "utf-8")
        (work / "out/asked.tsv").write_text("".join("\t".join(r) + "\n" for r in rows), "utf-8")

        def lay(run):
            for m in run.order:
                m.kept = [k for k, i in enumerate(m.ids) if i in run.wanted and i not in run.out]

        def batch(run, modules):
            run.out.update({i: "refused" for i in run.wanted if run.name[i] in refused})

        def last(run, tree):
            return {f"{check.LIB}.{m.name}": len(m.kept) for m in run.order}

        def recheck(call, statements, labels):
            statements.mkdir()
            (statements / "axioms.txt").write_text(check.EPS, "utf-8")
            return 0, "passed\n", "1", [check.EPS_EXISTS] + ["\n"] * (len(labels) - 1)

        out = io.StringIO()
        with (
            mock.patch.object(check, "ProcessPoolExecutor", Serial),
            mock.patch.object(check.Run, "lay", lay),
            mock.patch.object(check.Run, "batch", batch),
            mock.patch.object(check.Run, "last", last),
            mock.patch.object(check, "recheck", recheck),
            contextlib.redirect_stdout(out),
        ):
            try:
                status = check.main([str(work), str(work / "antt"), "claim"])
            except SystemExit as e:
                status = e.code
        return status, out.getvalue()

    def test_both_copies_proved_pass(self):
        status, out = self.verdict([self.PLAIN, self.AT_PROP], self.ROWS)
        self.assertEqual(status, 0, out)
        self.assertIn("PASSED", out)

    def test_a_refused_copy_at_prop_fails(self):
        status, out = self.verdict([self.PLAIN, self.AT_PROP], self.ROWS, refused={"claim_at_prop"})
        self.assertEqual(status, 1, out)
        self.assertIn("not proved: claim@u", out)

    def test_a_copy_that_no_draft_has_fails(self):
        status, out = self.verdict([self.PLAIN], self.ROWS)
        self.assertEqual(status, 3, out)
        self.assertNotIn("PASSED", out)

    def test_rows_for_another_name_fail(self):
        status, out = self.verdict([self.PLAIN], [("other", "other", "claim")])
        self.assertEqual(status, 3, out)
        self.assertIn("asked for other names", out)


class FileNames(unittest.TestCase):
    def test_no_label_takes_the_file_of_another(self):
        names = load().file_names(["axioms", "Axioms", "a/b", "x" * 300])
        self.assertEqual(names, ["axioms", "Axioms-2", "a_b", "x" * 60])


if __name__ == "__main__":
    unittest.main()
