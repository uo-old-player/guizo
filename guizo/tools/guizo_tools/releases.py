# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""The sizes and the times of each compiler to download, for guizo/docs/BENCHMARKS.md.

They are read from the records of the runs of the workflow `toolchain`, up to the one that guizo/toolchain/released.toml
names. `python3 guizo/tools/run.py refresh` writes them between two marks of the page, and `docs-check` finds a page
that fell behind. So a release adds its rows without an edit by hand, and the tables grow down, where a page has room.
"""

from __future__ import annotations

from pathlib import Path

from . import records

PAGE = "guizo/docs/BENCHMARKS.md"
START = "<!-- Written by `python3 guizo/tools/run.py refresh` from the records of the workflow toolchain. -->\n"
END = "<!-- End of what is written. -->\n"


def _listed(parts: list[str]) -> str:
    return parts[0] if len(parts) == 1 else f"{', '.join(parts[:-1])} and {parts[-1]}"


def packed(root: Path) -> list[tuple[str, dict]]:
    """The records of the compilers that were offered, with their names, the first one first."""
    last = records.number(records.load(root / records.RELEASED)["record"])
    return [it for it in reversed(list(records.of_the_kind(root, "toolchain"))) if records.number(it[0]) <= last]


def _file(record: dict, name: str) -> str:
    [size] = [it["bytes"] for it in record["files"] if it["file"] == name]
    return f"{size:,}"


def _step(record: dict, name: str) -> str:
    [seconds] = [it["seconds"] for it in record["steps"] if it["step"] == name]
    return f"{seconds:,}"


def _tried(record: dict, name: str) -> str:
    """The seconds that a command took on each system, in the order of the systems."""
    found = [it["seconds"] for system in record["tried"] for it in system["commands"] if it["command"] == name]
    if not found:
        return "There was none"
    if len(found) != len(record["tried"]):
        raise ValueError(f"{record['build_info']['version']}: {name} was not tried on every system")
    return _listed([str(it) for it in found])


def _systems(record: dict) -> str:
    """The names of the systems, without what stands behind the number of a version: Ubuntu 24.04, Debian 12."""
    names = []
    for it in record["tried"]:
        words = it["system"].replace("GNU/Linux ", "").replace("Fedora Linux", "Fedora").split()
        names.append(f"{words[0]} {'.'.join(words[1].split('.')[:2])}")
    return _listed(names)


def section(root: Path) -> str:
    """What stands between the two marks."""
    found = packed(root)
    runs = [f"`{it['build_info']['version']}` on {it['run']['createdAt'][:10]} by [run {it['run']['databaseId']}]({it['run']['url']})"
            f" ([raw data](../measurements/{name}))" for name, it in found]
    every = [it for _, it in found]
    if len({_systems(it) for it in every}) != 1:
        raise ValueError("the compilers were not all tried on the same systems, in the same order")
    sizes = _table(
        ["Version", "Packed with zstd, bytes", "Packed with gzip, bytes", "Recorded proofs, bytes", "Installed, KiB"],
        [[_file(it, "guizo-x86_64-linux.tar.zst"), _file(it, "guizo-x86_64-linux.tar.gz"), _file(it, "guizo-recorded-proofs.tar.gz"),
          f"{it['installed_kib']:,}"] for it in every], every)
    times = _table(
        ["Version", "The proofs", "The library", "`guizo prove`", "`guizo check`", "A new checkout"],
        [[_step(it, "proofs"), _step(it, "library"), _tried(it, "prove"), _tried(it, "check"), _step(it, "checkout")] for it in every], every)
    return f"""\
Each pre-release was packed on a hosted machine with 4 logical processors, and tried there and in three containers on others (MEASURED, one run of each): {_listed(runs)}. One sample of each does not show that one is faster than another.

{sizes}
Only a checkout needs the recorded proofs.

These are the seconds that each part took:

{times}
- **The proofs** are those of the logic, of the nine crates of the library and of one small program.
- **The library** was compiled.
- **`guizo prove`** and **`guizo check`** ran on the example that splits a price, on {_systems(every[0])}, in this order.
- **A new checkout** made its first proof, with Bazel and the recorded proofs.
"""


def _table(heads: list[str], cells: list[list[str]], every: list[dict]) -> str:
    """A table with a row for each compiler, the first one first."""
    rows = [heads, ["---"] + ["---:"] * (len(heads) - 1), *([f"`{it['build_info']['version']}`", *row] for it, row in zip(every, cells))]
    return "".join(f"| {' | '.join(row)} |\n" for row in rows)


def page(root: Path, text: str) -> str:
    """The text of the page, with what is between the marks as it has to be."""
    if text.count(START) != 1 or text.count(END) != 1 or text.index(START) > text.index(END):
        raise ValueError(f"{PAGE}: the two marks of what is written there have to stand once each, in their order")
    before, rest = text.split(START)
    return f"{before}{START}{section(root)}{END}{rest.split(END)[1]}"
