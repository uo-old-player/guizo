#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# After Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
# the idea of a manual inside the command. No code or text of it is here.

"""Makes the pages that `guizo guide` prints, out of the documents of this repository.

package.sh runs it for the archive. A link from one page to another becomes the command that prints it, and any
other link to a file becomes its address, because the archive does not have the file.

Usage: guide.py FOLDER
"""

import posixpath
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
ADDRESS = "https://github.com/guizo-project/guizo/blob/main/"
PAGES = (
    ("start", "guizo/toolchain/README.md", "install, prove, build and run a program"),
    ("language", "rattle/docs/GUIDE.md", "the language, for someone who knows Rust"),
    ("reference", "rattle/docs/REFERENCE.md", "the language and the compiler, part by part"),
    ("commands", "guizo/cargo/README.md", "tests, times, coverage, fuzzing and packages"),
    ("small-programs", "guizo/docs/SMALL_PROGRAM.md", "two programs with their contracts and proofs"),
    ("by-hand", "rattle/docs/BY_HAND.md", "how to prove by hand what the compiler does not"),
    ("staged-values", "guizo/docs/STAGED_VALUES.md", "values that can be used only once"),
    ("crates", "guizo/crates/README.md", "how to use a crate from crates.io"),
    ("glossary", "guizo/docs/GLOSSARY.md", "the words of proofs, in two sentences each"),
    ("questions", "guizo/docs/QUESTIONS.md", "short answers to common doubts"),
    ("guarantees", "guizo/docs/GUARANTEES.md", "what is proved, what is tested and what is trusted"),
    ("limits", "guizo/docs/KNOWN_LIMITATIONS.md", "what does not work"),
)
LINK = re.compile(r"(\[[^\[\]]*)?\]\((?![a-z]+:|#)([^)#\s]+)(#[^)\s]*)?\)")


def page(source: str, text: str) -> str:
    """The text with links that work outside of the repository."""
    names = {path: name for name, path, _ in PAGES}

    def link(found: re.Match) -> str:
        path = posixpath.normpath(posixpath.join(posixpath.dirname(source), found[2]))
        if path in names:
            label = found[1][1:] if found[1] else "]"
            return f"{label} (`guizo guide {names[path]}`)"
        return f"{found[1] or ''}]({ADDRESS}{path}{found[3] or ''})"

    lines, code = [], False
    for line in text.splitlines():
        if line.lstrip().startswith("```"):
            code = not code
        lines.append(line if code else LINK.sub(link, line))
    start = next(at for at, line in enumerate(lines) if line.startswith("# "))
    return "\n".join(lines[start:]) + "\n"


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit("usage: guide.py FOLDER")
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, source, _ in PAGES:
        (out / f"{name}.md").write_text(page(source, (ROOT / source).read_text(encoding="utf-8")), encoding="utf-8")
    (out / "topics.tsv").write_text("".join(f"{name}\t{what}\n" for name, _, what in PAGES), encoding="utf-8")


if __name__ == "__main__":
    main()
