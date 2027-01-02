# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The address of the repository, and how to change it everywhere at once.

A page sends its reader to the code, to the versions and to the form for a new issue. When the project moves, those
links have to move with it. A link to an issue, a pull request, a commit or a run tells what happened, and stays.
"""

from __future__ import annotations

import re
import subprocess
import tomllib
from dataclasses import dataclass
from pathlib import Path

FILE = "guizo/registry/address.toml"
HOST = "https://github.com"
# What a version said when it came out, and what was measured or corrected. None of it is written again.
KEPT = ("CHANGELOG.md", "guizo/changes/", "guizo/measurements/", "guizo/registry/", "guizo/site/faults", "guizo/toolchain/notes/")
_NAME = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?/[A-Za-z0-9_-]+")


@dataclass(frozen=True)
class Address:
    now: str
    first: str
    last_run: int

    @property
    def forge(self) -> str:
        return f"{HOST}/{self.now}"

    @property
    def issues(self) -> str:
        return f"{HOST}/{self.first}/issues"

    def run(self, number: int | str) -> str:
        """The page of a run, in the repository that made it."""
        return f"{HOST}/{self.first if int(number) <= self.last_run else self.now}/actions/runs/{number}"


def read(root: Path) -> Address:
    said = tomllib.loads((root / FILE).read_text(encoding="utf-8"))
    for key in ("now", "first"):
        if not _NAME.fullmatch(said[key]):
            raise ValueError(f"{FILE}: {key} is not OWNER/NAME: {said[key]!r}")
    return Address(said["now"], said["first"], said["last_run"])


def _living(name: str) -> re.Pattern[str]:
    """The name of a repository, but not in the address of something that happened there."""
    return re.compile(rf"(?<![\w-]){re.escape(name)}(?![\w-])(?!/(?:actions/runs|issues|pull)/\d)(?!/commit/)")


def pages(root: Path, name: str) -> list[str]:
    """The tracked files that send a reader to the repository `name`."""
    listed = subprocess.run(["git", "-C", str(root), "grep", "-lzIF", "-e", name], capture_output=True, check=False)
    if listed.returncode not in (0, 1):
        raise RuntimeError(listed.stderr.decode("utf-8", "replace").strip())
    found = [it for it in listed.stdout.decode("utf-8").split("\0") if it and not it.startswith(KEPT)]
    return [it for it in found if _living(name).search((root / it).read_bytes().decode("utf-8"))]


def move(root: Path, new: str) -> list[str]:
    """Writes the new address in every page that has the old one, and in the registry. Says which files it wrote."""
    if not _NAME.fullmatch(new):
        raise ValueError(f"not OWNER/NAME: {new!r}")
    old = read(root).now
    if new == old:
        return []
    written = pages(root, old)
    for name in written:
        path = root / name
        path.write_bytes(_living(old).sub(lambda _: new, path.read_bytes().decode("utf-8")).encode("utf-8"))
    path = root / FILE
    text, count = re.subn(r'(?m)^now = "[^"\n]*"', lambda _: f'now = "{new}"', path.read_bytes().decode("utf-8"))
    if count != 1:
        raise ValueError(f"{FILE}: `now` has to stand on one line of its own")
    path.write_bytes(text.encode("utf-8"))
    return [*written, FILE]
