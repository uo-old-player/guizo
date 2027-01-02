# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Writes the files that say what other files of the repository say first.

`python3 guizo/tools/run.py refresh` writes them, and `docs-check` finds one that fell behind. They are:

- `.github/README.md`, the page of the repository, from pages/repository.txt. Its commands, its promise and its error
  are those that the site shows, and its numbers are those of guizo/registry/figures.toml.
- the pictures of that page that count nothing, from banner.py. The others it takes from the site.
- the numbers in the pages of guizo/docs that figures.toml names.
- guizo/docs/FEATURES.md, which says what works and what does not, from guizo/registry/features.toml.
- the sizes and the times of each compiler to download, in guizo/docs/BENCHMARKS.md, from releases.py.

So a correction, a record or a release changes them all without an edit by hand, and the page of the repository and
the site cannot say two things.
"""

from __future__ import annotations

import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent
sys.path[:0] = [str(SITE), str(SITE.parent / "tools")]

import banner  # noqa: E402
import build  # noqa: E402
from guizo_tools import address, features, figures, ports, records, registry, releases  # noqa: E402

PAGE = ".github/README.md"


def refusal(root: Path) -> str:
    """The error of the example with its mistake: what broke, and the promise. The rest of the goal is left out."""
    refused = records.released(root)["refused"]
    promise, mark, _ = refused["goal"].partition("⟧")
    if not mark:
        raise build.Unfit("the goal that was refused does not name a promise")
    return f"{refused['error']}\n...\n    {promise}{mark} ..."


def listed(root: Path) -> tuple[list[features.Area], list[features.Feature], list[ports.Port], dict[str, str]]:
    """What works and what does not, the ports, and the address of each project that something came from."""
    upstreams, wrong = registry.load(root / "guizo/registry/upstreams.toml", require_base=True)
    taken, problems = ports.load(root / "guizo/registry/ports.toml", upstreams, root)
    areas, rows, more = features.load(root, taken)
    if wrong := [*wrong, *problems, *more]:
        raise build.Unfit(f"{features.FILE}: {'; '.join(wrong)}")
    return areas, rows, taken, {it.id: it.url for it in upstreams}


def moved(place: address.Address) -> str:
    """What a reader is told first while the project works away from its first repository."""
    if place.now == place.first:
        return ""
    return (f"\n> [!NOTE]\n> The project goes on here. Nobody can change [its first repository]({address.HOST}/{place.first}) for now. "
            "The issues and pull requests there can still be read, and new ones belong here.\n")


def page(root: Path) -> str:
    """The page that the forge shows for the repository."""
    areas, rows, *_ = listed(root)
    values = build.plain(root) | {
        "promise": "\n".join(next(it for it in build.programs.demos(root) if it.id == "cent").lines).partition("\n{\n")[0],
        "refusal": refusal(root),
        "forge": build.FORGE,
        "moved": moved(build.PLACE),
        "address": build.ADDRESS,
        "features": features.summary(areas, rows),
        "features_all": str(len(rows)),
    }
    return build.fill((SITE / "pages/repository.txt").read_text(encoding="utf-8"), values, "repository.txt")


def files(root: Path) -> dict[str, str]:
    """Each of the files as it has to be, by its path."""
    found = figures.refreshed(root, figures.load(root))
    text = found.get(releases.PAGE) or (root / releases.PAGE).read_text(encoding="utf-8")
    found[releases.PAGE] = releases.page(root, text)
    areas, rows, taken, addresses = listed(root)
    found |= {PAGE: page(root), features.PAGE: features.page(areas, rows, features.runs(root), taken, addresses)}
    return found | {f".github/{name}": drawn for name, drawn in banner.pictures().items() if not name.startswith(banner.COUNTING)}


def behind(root: Path) -> dict[str, str]:
    """Those that are not as they have to be."""
    return {name: text for name, text in files(root).items() if not (root / name).is_file() or (root / name).read_bytes() != text.encode("utf-8")}


def write(root: Path) -> list[str]:
    changed = behind(root)
    for name, text in changed.items():
        (root / name).write_text(text, encoding="utf-8", newline="\n")
    return sorted(changed)
