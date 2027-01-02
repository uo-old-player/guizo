# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""How many of the public functions of the library have a contract, by part of it.

A function counts when its header has an `ensures`: a promise of what it gives back or does, beyond the safety that is
proved of all of them. It says nothing of how much a contract promises, and a function that is public inside of a
module that is not counts too. The tests and the libraries that say themselves that they are unproved are left out.
"""

from __future__ import annotations

import re
from pathlib import Path
from typing import NamedTuple

LIBRARY = "rattle/library"
LEFT_OUT = frozenset({"tests", "unproved", "benches"})
FUNCTION = re.compile(r"^([ \t]*)pub (?:const |unsafe |async |extern \"C\" )*fn \w+")
PROMISE = re.compile(r"^\s*ensures\b", re.M)


class Part(NamedTuple):
    name: str
    promised: int
    functions: int


def headers(text: str) -> list[str]:
    """The header of each public function: from its first line to the line that opens its body."""
    lines, found = text.split("\n"), []
    for at, line in enumerate(lines):
        if not (it := FUNCTION.match(line)):
            continue
        end = at
        # The body opens on the line of the function, or in a line of its own at the same depth.
        if not line.rstrip().endswith(("{", "}", ";")):
            end += 1
            while end < len(lines) and lines[end].rstrip() != it[1] + "{" and not lines[end].rstrip().endswith(";"):
                end += 1
        found.append("\n".join(lines[at:end]) if end > at else line)
    return found


def count(root: Path) -> list[Part]:
    library = root / LIBRARY
    counts: dict[str, list[int]] = {}
    for path in sorted(library.rglob("*.rt")):
        parts = path.relative_to(library).parts
        if LEFT_OUT & set(parts):
            continue
        name = "/".join(parts[:3] if parts[0] == "third_party" else parts[:1])
        at = counts.setdefault(name, [0, 0])
        for header in headers(path.read_text(encoding="utf-8")):
            at[0] += bool(PROMISE.search(header))
            at[1] += 1
    return [Part(name, *it) for name, it in counts.items() if it[1]]


def total(parts: list[Part]) -> Part:
    return Part("all", sum(it.promised for it in parts), sum(it.functions for it in parts))


def table(parts: list[Part]) -> str:
    lines = ["| Part of the library | Public functions | With a contract |", "|---|---:|---:|"]
    for it in [*sorted(parts, key=lambda it: -it.functions), total(parts)]:
        lines.append(f"| {it.name} | {it.functions:,} | {it.promised:,} ({100 * it.promised // it.functions} %) |")
    return "\n".join(lines)
