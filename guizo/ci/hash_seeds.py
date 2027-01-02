# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Refuses a hash map or set of guizo/stack that is made with the default seed, unless a comment says why.

With Guizo, `HashMap` and `HashSet` of the standard library have a fixed seed by default, so a stranger who chooses the
keys can make them all collide. Name the hasher instead: `HashMap::with_hasher(RandomState::new())`, with
`RandomState` in the type too. Where no stranger chooses a key, say so on the line, or on the line above:
`// fixed seed: why`. A type that names `RandomState` may be made with `default()`: say `// random seed: why` there.

This looks at constructors that name the type. It does not see `Default::default()`, `#[derive(Default)]` or a
`collect()` into a map whose type is written elsewhere. Tests are passed over.

Usage: python3 guizo/ci/hash_seeds.py [FOLDER]
"""

import re
import sys
from pathlib import Path

STACK = Path(__file__).resolve().parents[1] / "stack"
MADE = re.compile(
    r"\b(?:HashMap|HashSet|CaptureNameMap)(?:\s*::\s*<[^;=()]*>)?\s*::\s*(?:new|default|with_capacity|from|from_iter)\b"
    r"|\bcollect\s*::\s*<\s*(?:std::collections::)?Hash(?:Map|Set)\b"
)
SAID = re.compile(r"//.*\b(?:fixed|random) seed:\s*\S")


def is_test(name: str) -> bool:
    parts = name.split("/")
    return "tests" in parts[:-1] or parts[-1].rsplit(".", 1)[0].endswith("tests")


def found(folder: Path = STACK) -> list[str]:
    """`FILE:LINE: the line` for each map or set that says nothing of its seed."""
    said = []
    for path in sorted(folder.rglob("*")):
        name = path.relative_to(folder).as_posix()
        if path.suffix not in (".rs", ".rt") or not path.is_file() or is_test(name):
            continue
        before = ""
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            code = line.split("//", 1)[0]
            above = before.lstrip().startswith("//") and SAID.search(before)
            if MADE.search(code) and not SAID.search(line) and not above:
                said.append(f"{name}:{number}: {line.strip()}")
            before = line
    return said


def main() -> int:
    said = found(Path(sys.argv[1]) if len(sys.argv) > 1 else STACK)
    for line in said:
        print(line)
    if said:
        print(f"{len(said)} without a seed drawn at random or a comment `// fixed seed: why`: see guizo/ci/hash_seeds.py")
    return 1 if said else 0


if __name__ == "__main__":
    sys.exit(main())
