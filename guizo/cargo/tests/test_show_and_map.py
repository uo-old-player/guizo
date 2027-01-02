# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Written by the Guizo project. The rest of this folder is from Open Rattle (https://github.com/openrattleorg/rattle)
# at commit a0582d826dd6f805ca2345c12ac156852eceab3c. Nothing of this file is from there.

"""Tests of `cargo guizo show` and `map`. A script takes the place of the language server: it knows a function on one
line, a module with its end on a line of its own, and the uses that are not through another crate. With GUIZO_LSP in
the environment, the last class asks the real server.

Run: python3 -m unittest discover -s tests -v
"""

import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from test_build import POSIX, Base, write
from test_cargo_guizo import SCRIPT

REAL = os.environ.get("GUIZO_LSP")
SERVER = r'''import json, pathlib, re, sys
from urllib.parse import unquote, urlsplit
read, sent = sys.stdin.buffer, sys.stdout.buffer
root = None

def lines(uri):
    return pathlib.Path(unquote(urlsplit(uri).path)).read_text().split("\n")

def spot(line, start, end):
    return {"start": {"line": line, "character": start}, "end": {"line": line, "character": end}}

def tree(uri):
    out, inside = [], None
    for number, line in enumerate(lines(uri)):
        found = re.search(r"\b(fn|mod) (\w+)", line)
        if line == "}":
            inside = None
        if found:
            area = spot(number, 0, len(line))
            if line.endswith("{"):
                area["end"] = {"line": lines(uri).index("}", number), "character": 1}
            one = {"name": found[2], "kind": 12 if found[1] == "fn" else 2, "range": area,
                   "selectionRange": spot(number, *found.span(2)), "children": []}
            (out if inside is None else inside["children"]).append(one)
            inside = one if found[1] == "mod" else inside
    return out

def flat(ones):
    for one in ones:
        yield one
        yield from flat(one["children"])

def files():
    return [path.as_uri() for path in sorted(root.rglob("*.rt"))]

def answer(method, params):
    global root
    uri = params.get("textDocument", {}).get("uri")
    if method == "initialize":
        root = pathlib.Path(unquote(urlsplit(params["rootUri"]).path))
        return {"capabilities": {}}
    if method == "workspace/symbol":
        return [{"name": one["name"], "kind": one["kind"], "location": {"uri": u, "range": one["selectionRange"]}}
                for u in files() for one in flat(tree(u)) if params["query"][0] in one["name"]]
    if method == "textDocument/documentSymbol":
        return tree(uri)
    line = params["position"]["line"]
    if method == "textDocument/hover":
        above = lines(uri)[line - 1] if line else ""
        docs = "\n\n" + above[4:] if above.startswith("/// ") else ""
        return {"contents": {"kind": "plaintext", "value": lines(uri)[line].strip().replace(" }", "") + docs}}
    name = next(one["name"] for one in flat(tree(uri)) if one["selectionRange"]["start"]["line"] == line)
    return [{"uri": u, "range": spot(n, m.start(1), m.end(1))} for u in files() for n, text in enumerate(lines(u))
            for m in re.finditer(r"(?<!fn )(?<!::)\b(%s)\(" % name, text)]

while header := read.readline():
    read.readline()
    message = json.loads(read.read(int(header.split(b":")[1])))
    if "id" in message:
        if (root or pathlib.Path("/nothing")).joinpath("ENDS").exists():
            sys.exit(3)
        send = {"jsonrpc": "2.0", "id": message["id"], "result": answer(message["method"], message["params"])}
        body = json.dumps(send).encode()
        note = b'{"jsonrpc": "2.0", "method": "window/logMessage", "params": {}}'
        for text in (note, body):  # an answer can come after something else
            sent.write(b"Content-Length: %d\r\n\r\n" % len(text) + text)
        sent.flush()
'''
MAIN = """fn main() {
    helper(low::step(1));
}
fn helper(x: u32) { x; }
mod tests {
    fn one() { super::helper(1); helper(2); }
    // step by step
}
"""
LOW = """/// The next one.
pub fn step(x: u32) -> u32 requires { x < 9 } { x + 1 }
"""


@unittest.skipUnless(POSIX, "the stand-in is a script")
class ShowAndMap(Base):
    def setUp(self):
        super().setUp()
        server = self.tmp / "guizo-lsp"
        server.write_text("#!%s\n%s" % (sys.executable, SERVER), encoding="utf-8")
        server.chmod(0o755)
        patcher = mock.patch.dict(os.environ, {"GUIZO_LSP": str(server)})
        patcher.start()
        self.addCleanup(patcher.stop)
        self.folder = self.project("app")
        write(self.folder / "src/main.rt", MAIN)
        write(self.folder / "low/src/lib.rt", LOW)
        write(self.folder / "target/old.rt", "fn step() {}\n")

    def test_show_prints_the_declaration_and_its_comment(self):
        code, out, err = self.run_in(self.folder, "show", "step")
        self.assertEqual((code, out), (0, "low/src/lib.rt:2\n    pub fn step(x: u32) -> u32 requires { x < 9 { x + 1\n"
                                          "\n    The next one.\n"), err)

    def test_callers_are_named_with_their_function(self):
        _, out, _ = self.run_in(self.folder, "show", "helper", "--callers")
        self.assertIn("    used on 2 lines:\n      src/main.rt:2  in main  helper(low::step(1));\n"
                      "      src/main.rt:6  in one  fn one() { super::helper(1); helper(2); }\n", out)
        self.assertNotIn("the word is on", out)

    def test_a_use_that_the_server_does_not_see_is_not_passed_over(self):
        _, out, _ = self.run_in(self.folder, "show", "step", "--callers")
        self.assertIn("    used on 0 lines\n    the word is on 1 other line, which may mean something else:\n"
                      "      src/main.rt:2  in main  helper(low::step(1));\n", out)

    def test_a_path_chooses_among_the_same_names(self):
        self.assertIn("src/main.rt:6 in tests\n", self.run_in(self.folder, "show", "tests::one")[1])
        self.assertEqual(self.run_in(self.folder, "show", "low::step")[0], 0)
        self.assertEqual(self.run_in(self.folder, "show", "tests::step")[0], 1)

    def test_a_name_that_is_not_there_is_an_error_with_those_near_it(self):
        code, out, err = self.run_in(self.folder, "show", "hepler")
        self.assertEqual((code, out), (1, ""))
        self.assertIn("nothing here is named hepler. Near it: helper", err)

    def test_map_has_each_file_but_not_target(self):
        code, out, err = self.run_in(self.folder, "map")
        self.assertEqual((code, out), (0, "low/src/lib.rt\n     2  pub fn step(x: u32) -> u32\n\nsrc/main.rt\n"
                                          "     1  fn main()\n     4  fn helper(x: u32)\n     5  mod tests\n"
                                          "     6    fn one()\n"), err)
        self.assertEqual(self.run_in(self.folder, "map", "low", "--names")[1], "low/src/lib.rt\n     2  step\n")

    def test_map_of_nothing_is_an_error(self):
        (self.folder / "empty").mkdir()
        code, _, err = self.run_in(self.folder, "map", "empty")
        self.assertEqual(code, 1)
        self.assertIn("there is no .rt or .rs file", err)

    def test_a_server_that_ends_is_an_error_and_no_empty_answer(self):
        write(self.folder / "ENDS")
        code, out, err = self.run_in(self.folder, "map")
        self.assertEqual((code, out), (1, ""))
        self.assertIn("the language server ended early", err)


class OneFile(unittest.TestCase):
    def test_no_name_is_defined_twice(self):
        # The command is one file: a second function of the same name takes the place of the first, everywhere.
        names = re.findall(r"(?m)^(?:def|class) (\w+)", SCRIPT.read_text(encoding="utf-8"))
        self.assertEqual(sorted({name for name in names if names.count(name) > 1}), [])


@unittest.skipUnless(REAL, "set GUIZO_LSP to the server of guizo/stack/lsp to run it")
class TheRealServer(unittest.TestCase):
    def test_a_program_with_a_promise(self):
        with tempfile.TemporaryDirectory() as tmp:
            write(Path(tmp) / "app/src/main.rt", "/// Twice.\nfn double(x: u8) -> u8\n    requires { x < 128 }\n{\n"
                                                 "    x + x\n}\n\nfn main() {\n    double(2);\n}\n")

            def ask(*argv):
                return subprocess.run([sys.executable, str(SCRIPT), *argv], cwd=Path(tmp) / "app", check=True,
                                      capture_output=True, text=True, encoding="utf-8").stdout
            self.assertEqual(ask("show", "double", "--callers"),
                             "src/main.rt:2\n    fn double(x: u8) -> u8\n        requires { x < 128 }\n\n    Twice.\n\n"
                             "    used on 1 line:\n      src/main.rt:9  in main  double(2);\n")
            self.assertEqual(ask("map"), "src/main.rt\n     2  fn double(x: u8) -> u8\n     8  fn main()\n")


if __name__ == "__main__":
    unittest.main()
