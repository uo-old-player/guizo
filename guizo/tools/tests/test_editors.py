# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Tests of the files for editors in guizo/stack/lsp/editor: they can be read, they name the same language, and they
start `guizo lsp`. If Vim is here, it colors a program with them. No other editor is opened."""

import json
import re
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EDITOR = ROOT / "guizo/stack/lsp/editor"


def settings(name: str) -> dict:
    """A file of JSON with lines of comments, which Sublime Text and Zed read."""
    return json.loads(re.sub(r"(?m)^//.*$", "", (EDITOR / name).read_text(encoding="utf-8")))


class Editors(unittest.TestCase):
    def test_helix_has_the_language_and_starts_the_server(self):
        data = tomllib.loads((EDITOR / "helix/languages.toml").read_text(encoding="utf-8"))
        language, = data["language"]
        self.assertEqual((language["name"], language["file-types"], language["grammar"]), ("rattle", ["rt"], "rust"))
        server = data["language-server"][language["language-servers"][0]]
        self.assertEqual([server["command"], *server["args"]], ["guizo", "lsp"])
        queries = sorted((EDITOR / "helix/queries" / language["name"]).iterdir())
        self.assertIn("highlights.scm", [path.name for path in queries])
        for path in queries:
            self.assertEqual(path.read_text(encoding="utf-8").splitlines()[-1], "; inherits: rust")

    def test_sublime_has_the_language_and_starts_the_server_for_it(self):
        syntax = (EDITOR / "sublime/Rattle.sublime-syntax").read_text(encoding="utf-8")
        self.assertTrue(syntax.startswith("%YAML 1.2\n---\n"))
        scope = re.search(r"(?m)^scope: (\S+)$", syntax)[1]
        self.assertRegex(syntax, r"(?m)^extends: Packages/Rust/Rust\.sublime-syntax\nfile_extensions:\n  - rt$")
        client = settings("sublime/LSP.sublime-settings")["clients"]["guizo"]
        self.assertEqual(client["selector"], scope)
        self.assertEqual(client["command"], ["HOME_FOLDER/.guizo/bin/guizo", "lsp"])

    def test_zed_starts_the_server_for_the_files(self):
        data = settings("zed/settings.json")
        self.assertEqual(data["file_types"], {"Rust": ["rt"]})
        self.assertEqual(data["lsp"]["rust-analyzer"]["binary"], {"path": "HOME_FOLDER/.guizo/bin/guizo", "arguments": ["lsp"]})

    def test_neovim_starts_the_server_of_the_name_that_the_file_has(self):
        enabled = re.search(r'vim\.lsp\.enable\("(\w+)"\)', (EDITOR / "nvim/plugin/guizo.lua").read_text(encoding="utf-8"))[1]
        server = (EDITOR / "nvim/lsp" / (enabled + ".lua")).read_text(encoding="utf-8")
        self.assertIn('own, "lsp" }', server)
        self.assertIn('filetypes = { "rattle" }', server)

    def test_the_archive_gets_each_folder(self):
        script = (ROOT / "guizo/toolchain/package.sh").read_text(encoding="utf-8")
        copied = re.search(r"cp -r \"\$root\"/guizo/stack/lsp/editor/\{([a-z,]+)\}", script)[1].split(",")
        self.assertEqual(copied, sorted(path.name for path in EDITOR.iterdir() if path.is_dir()))

    @unittest.skipUnless(shutil.which("vim"), "there is no vim here")
    def test_vim_colors_a_program(self):
        with tempfile.TemporaryDirectory() as tmp:
            source, out = Path(tmp) / "main.rt", Path(tmp) / "out"
            source.write_text("fn main() {}\n", encoding="utf-8")
            done = subprocess.run(
                ["vim", "-N", "-u", "NONE", "-i", "NONE", "-n", "-es", "--cmd", f"set rtp^={EDITOR / 'nvim'}",
                 "--cmd", "filetype plugin indent on", "--cmd", "syntax on", str(source),
                 "-c", "let said = [&filetype, &commentstring, synIDattr(synID(1, 1, 1), 'name')]",
                 "-c", f"call writefile(said, '{out}')", "-c", "qa!"],
                capture_output=True, text=True, timeout=60, stdin=subprocess.DEVNULL)
            if "+syntax" not in subprocess.run(["vim", "--version"], capture_output=True, text=True).stdout:
                self.skipTest("this vim has no colors")
            self.assertTrue(out.exists(), done.stdout + done.stderr)
            self.assertEqual(out.read_text(encoding="utf-8").splitlines(), ["rattle", "// %s", "rustKeyword"])


if __name__ == "__main__":
    unittest.main()
