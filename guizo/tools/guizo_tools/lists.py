# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Lists that many changes add to, with a file for each change.

Two pull requests that add an entry at the end of one file cannot both be merged as they are. So an entry stands in a
file of its own, in the folder that has the name of the list: `corrections.toml` goes on in `corrections/368.toml`,
and `policy.toml` in `policy/368.toml`. The number is that of the pull request, or a name where there is none. An
entry says there what it says in the list. The list itself keeps the entries of before 2026-12-27, and its head
explains them.

CHANGELOG.md does the same: what came in since the last version stands in guizo/changes, a file for each change, and
`python3 guizo/tools/run.py changelog` moves it into the changelog when a version comes out.
"""

from __future__ import annotations

import re
import tomllib
from pathlib import Path

CHANGELOG = "CHANGELOG.md"
CHANGES = "guizo/changes"
UNRELEASED = "## Unreleased\n"
# As "Keep a Changelog" has them.
KINDS = ("Added", "Changed", "Deprecated", "Removed", "Fixed", "Security")


class Unfit(ValueError):
    """A file of a change that says something it may not."""


def _in_order(found: list[Path]) -> list[Path]:
    """By their numbers, and those without one behind them, by their names."""
    return sorted(found, key=lambda it: (not it.stem.isdecimal(), int(it.stem) if it.stem.isdecimal() else 0, it.name))


def read(path: Path) -> dict:
    """A list in TOML, with the entries of the files in its folder behind its own. Such a file may only add entries to
    a list that is there, so none of them can change what the head of the list settles."""
    whole = tomllib.loads(path.read_text(encoding="utf-8"))
    for file in _in_order(list(path.with_suffix("").glob("*.toml"))):
        try:
            more = tomllib.loads(file.read_text(encoding="utf-8"))
        except tomllib.TOMLDecodeError as problem:
            raise Unfit(f"{file.name}: {problem}") from None
        for name, entries in more.items():
            if not _entries(entries) or not _entries(whole.get(name)):
                raise Unfit(f"{path.stem}/{file.name}: {name} is not a list of entries of {path.name}")
            whole[name] = [*whole[name], *entries]
    return whole


def _entries(value: object) -> bool:
    return isinstance(value, list) and bool(value) and all(isinstance(it, dict) for it in value)


def changes(root: Path) -> dict[str, list[str]]:
    """The lines of the files of guizo/changes, by the kind that each file says first."""
    found: dict[str, list[str]] = {}
    for file in _in_order(list((root / CHANGES).glob("*.md"))):
        kind = ""
        for line in file.read_text(encoding="utf-8").splitlines():
            if line.startswith("### ") and line[4:] in KINDS:
                kind = line[4:]
            elif re.match(r" *- \S", line) and kind:
                found.setdefault(kind, []).append(line)
            elif line:
                raise Unfit(f"{CHANGES}/{file.name}: a line is neither a point nor one of the kinds {', '.join(KINDS)}: {line[:60]!r}")
    return found


def changelog(root: Path) -> str:
    """CHANGELOG.md with what guizo/changes has, each line at the end of its kind."""
    text = (root / CHANGELOG).read_text(encoding="utf-8")
    came = changes(root)
    if not came:
        return text
    if UNRELEASED not in text:
        head, mark, rest = text.partition("\n## ")
        text = f"{head}\n{UNRELEASED}{mark}{rest}"
    start = text.index(UNRELEASED) + len(UNRELEASED)
    end = text.find("\n## ", start) + 1 or len(text)
    parts = re.split(r"^### (.+)\n", text[start:end], flags=re.M)
    listed = {kind: body.strip("\n") for kind, body in zip(parts[1::2], parts[2::2], strict=True)}
    for kind, lines in came.items():
        listed[kind] = "\n".join([*filter(None, [listed.get(kind, "")]), *lines])
    order = [*(it for it in KINDS if it in listed), *(it for it in listed if it not in KINDS)]
    said = "".join(f"### {kind}\n\n{listed[kind]}\n\n" for kind in order)
    before = parts[0].strip("\n")
    return text[:start] + "\n" + (f"{before}\n\n" if before else "") + said + text[end:]


def fold(root: Path) -> list[str]:
    """Writes that, and takes out the files that it came from."""
    text, taken = changelog(root), sorted((root / CHANGES).glob("*.md"))
    (root / CHANGELOG).write_text(text, encoding="utf-8", newline="\n")
    for file in taken:
        file.unlink()
    return [file.name for file in taken]
