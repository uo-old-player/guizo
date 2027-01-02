# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The files of guizo/community, which are other people's, and published by them.

`take.py` writes files.txt, with the SHA-256 of each file, and its `--check` says that each is what its origin has, with
the change that a patch of `fixes` makes. So an address in such a file, or a link that leads nowhere, is not this
project's: what the project wrote is in the patch, which is read like any file here. A file whose bytes are not the ones
of the list is read too, and a key or a token is a finding wherever it stands.
"""

from __future__ import annotations

import hashlib
from pathlib import Path

from . import scan

FOLDER = "guizo/community/"
THEIRS = ("email", "windows-user-path", scan.NOT_TEXT)


class Taken:
    def __init__(self, root: Path) -> None:
        self.sums: dict[str, str] = {}
        listed = root / FOLDER / "files.txt"
        for line in listed.read_text(encoding="utf-8").splitlines() if listed.is_file() else []:
            if line and not line.startswith("#"):
                here, there, name = line.split(" ", 2)
                if there != "-":
                    self.sums[FOLDER + name] = here

    def has(self, name: str, data: bytes) -> bool:
        """Whether these bytes are the ones of an origin, or the ones that a patch made of them."""
        return name in self.sums and hashlib.sha256(data).hexdigest() == self.sums[name]

    @staticmethod
    def are_theirs(finding: str) -> bool:
        """Whether a finding of the leak scan is of a kind that whoever wrote the file may have published of their own will.

        So is a file that is not text, such as an archive of test cases: nobody can read it here, and its bytes are the
        ones that its origin shows to everybody.
        """
        return finding.split(": ", 2)[1] in THEIRS
