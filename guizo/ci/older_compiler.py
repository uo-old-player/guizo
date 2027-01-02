# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Takes out of the sources, for stage 1 only, what the compiler of a release does not know yet, and puts it back.

A compiler of an earlier release refuses two things that later sources have: a `#[lang = "…"]` that names an item it
has never heard of, and a system in `#![targets(…)]` that it has never heard of. Neither changes what stage 1 does. A
language item is a name that the compiler looks up when it compiles some construct, and the sources of the compiler
itself use no construct newer than the compiler that reads them, or stage 1 would not be built at all. A system in the
list only says where else the crate builds. So stage 1 is built from sources without those names, and stages 2 to 5
from the sources as they are.

What is unknown is not written down anywhere: it is every name that the sources have now, and that the sources of
that compiler did not have.

Usage: older_compiler.py lay REVISION FOLDER   REVISION is the commit that the compiler was built from. The files, as
                                               they were, go to FOLDER, which must not exist
       older_compiler.py restore FOLDER        puts them back and deletes FOLDER. It is no error if there is none
"""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ITEM = re.compile(r'#\[lang = "(\w+)"\]')
TARGETS = re.compile(r"^#!\[targets\((.*)\)\]", re.M)
LIBRARY = ROOT / "rattle/library"
# The part that stage 0 writes is not in git, and has the list of systems too.
FOLDERS = ("rattle/library", "rattle/compiler", "rattle/third_party", "rattle/build/compiler")


def systems(text: str) -> set[str]:
    return {name for listed in TARGETS.findall(text) for name in re.findall(r'"([^"]+)"', listed)}


def then(revision: str, pattern: str) -> str:
    """The lines of the sources of that revision that have this in them."""
    run = subprocess.run(["git", "-C", str(ROOT), "grep", "-h", "-E", pattern, revision, "--", "rattle/library", "rattle/compiler"],
                         capture_output=True, encoding="utf-8")
    if run.returncode != 0 or not run.stdout:
        sys.exit(f"error: nothing in the sources of {revision} has {pattern}: {run.stderr.strip()}")
    return run.stdout


def without(text: str, items: set[str], names: set[str]) -> str:
    def line(found: re.Match[str]) -> str:
        return "" if found[1] in items else found[0]

    def listed(found: re.Match[str]) -> str:
        kept = [it.strip() for it in found[1].split(",") if it.strip().strip('"') not in names]
        return f"#![targets({', '.join(kept)})]"

    text = re.sub(r'^[ \t]*#\[lang = "(\w+)"\][ \t]*\n', line, text, flags=re.M)
    return TARGETS.sub(listed, text) if systems(text) & names else text


def lay(revision: str, folder: Path) -> None:
    # A link stands for a file that is here too, and is changed there.
    files = {path: path.read_text(encoding="utf-8") for it in FOLDERS for path in sorted((ROOT / it).rglob("*.rt"))
             if "tests" not in path.relative_to(ROOT).parts and not path.is_symlink()}
    library = "".join(text for path, text in files.items() if path.is_relative_to(LIBRARY))
    items = set(ITEM.findall(library)) - set(ITEM.findall(then(revision, r"#\[lang = ")))
    names = set().union(*map(systems, files.values())) - systems(then(revision, r"^#!\[targets\("))
    folder.mkdir(parents=True)
    changed = 0
    for path, text in files.items():
        new = without(text, items, names)
        if new == text:
            continue
        if left := items & set(ITEM.findall(new)):
            sys.exit(f"error: {path.relative_to(ROOT)} names {', '.join(sorted(left))} in a line that has something else too")
        kept = folder / path.relative_to(ROOT)
        kept.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, kept)
        path.write_text(new, encoding="utf-8", newline="")
        changed += 1
    print(f"for stage 1 only, {changed} files go without what {revision[:12]} did not know: "
          f"items {', '.join(sorted(items)) or 'none'}; systems {', '.join(sorted(names)) or 'none'}")


def restore(folder: Path) -> None:
    if not folder.is_dir():
        return
    for kept in sorted(folder.rglob("*.rt")):
        shutil.copy2(kept, ROOT / kept.relative_to(folder))
    shutil.rmtree(folder)


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["lay", revision, folder]:
            lay(revision, Path(folder).resolve())
        case ["restore", folder]:
            restore(Path(folder).resolve())
        case _:
            sys.exit(__doc__)
