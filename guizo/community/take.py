#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Takes the libraries of community.toml from clones of their projects, or checks that they are what was taken.

    take.py CLONES [--only FOLDER...]   writes the folders, files.txt and README.md; CLONES holds OWNER__NAME folders
    take.py --page                      writes README.md again, from results.jsonl and what is here
    take.py --record RUN --tested DIR --compiler NAME
                                        puts what guizo/ci/projects.py wrote into RUN in results.jsonl; DIR holds
                                        the folders that it ran on, and fixes/; NAME says which compiler it used
    take.py --check                     compares the folders with files.txt and fixes/, results.jsonl with the
                                        folders, and README.md with community.toml

A file has the bytes of the origin, unless a patch of fixes/ changes it. files.txt has the SHA-256 of each file, and
of the origin's too where a patch changed it. So a change by hand is found, with no clone and no network.

A line of results.jsonl names the files that were measured, by one digest of a folder and its patch, and the compiler.
A result of other files is not shown, and --check refuses it.
"""

import argparse
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

HERE = pathlib.Path(__file__).resolve().parent
LIST, README, FIXES = HERE / "files.txt", HERE / "README.md", HERE / "fixes"
# What guizo/ci/projects.py found, one line for each target, and then the digest of the files and the compiler.
RESULTS = HERE / "results.jsonl"
# Nothing here reads a picture of a page or a script of the origin, unless a source includes it.
NOT_KEPT = (".py", ".png", ".gif", ".jpg", ".ipynb", ".mp4", ".pdf", ".lock", ".gz", ".csv", ".patch")
NOTICES = re.compile(r"^(LICEN[CS]E|NOTICE|COPYING|COPYRIGHT|AUTHORS|PATENTS)", re.IGNORECASE)
# These speak to the tools and the people of the origin.
LEFT = re.compile(r"(^|/)(\.[^/]+(/.*)?|AGENTS\.md|CLAUDE\.md|CONTRIBUTING\.md|MODULE\.bazel|REPO\.bazel)$"
                  r"|^(benchmarks?|bench|docs|docker|editors|reports|scripts|site|skills|tree-sitter-[a-z]+)/")
LIMIT = 1_500_000
LABEL = re.compile(r'"//([^":]*)(?::([^"]*))?"')
MARK = "<!-- take.py writes what is below this line -->"


def git(clone, *words, **more):
    environment = os.environ | {"GIT_NO_LAZY_FETCH": "1"}
    return subprocess.run(["git", "-C", clone, *words], check=True, capture_output=True, env=environment, **more).stdout


def wanted(name, origin):
    folder, _, base = name.rpartition("/")
    if LEFT.search(name) or any(name == it or name.startswith(it + "/") for it in origin.get("leave", [])):
        return False
    below = "." in origin["take"] or any(name == it or name.startswith(it + "/") for it in origin["take"])
    if NOTICES.match(base):
        # A notice also counts for what is below its folder.
        return below or not folder or any(it.startswith(folder + "/") for it in origin["take"])
    return below and not name.endswith(NOT_KEPT)


def apply(folder, patch, *words, **more):
    """Applies a patch in `folder`, as if it were in no repository: git would else skip paths without a word."""
    environment = os.environ | {"GIT_CEILING_DIRECTORIES": str(folder.parent)}
    subprocess.run(["git", "-c", "core.autocrlf=false", "apply", "--whitespace=nowarn", *words, patch],
                   check=True, cwd=folder, env=environment, **more)


def take(origin, clones, stage):
    """Writes the folder of `origin` into `stage`."""
    clone = clones / origin["repository"].removeprefix("https://github.com/").replace("/", "__")
    commit, target = origin["commit"], stage / origin["folder"]
    if not re.fullmatch("[0-9a-f]{40}", commit):
        sys.exit(f"{origin['folder']}: the commit is not a whole one")
    taken = {}
    for line in git(clone, "ls-tree", "-r", "-l", "-z", commit).decode().split("\0"):
        if not line:
            continue
        facts, name = line.split("\t", 1)
        mode, kind, blob, size = facts.split()
        parts = name.split("/")
        if kind != "blob" or mode == "120000" or ".." in parts or not wanted(name, origin):
            continue
        if int(size) > LIMIT:
            print(f"left out for its size: {origin['folder']}/{name}, {size} bytes")
            continue
        data = git(clone, "cat-file", "blob", blob)
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        taken[name] = hashlib.sha256(data).hexdigest()
    if not any(NOTICES.match(name) for name in taken):
        sys.exit(f"{origin['folder']}: no licence was found")
    fix = FIXES / f"{origin['folder']}.patch"
    if fix.exists():
        apply(target, fix)
    return taken


def digest(data):
    return hashlib.sha256(data).hexdigest()


def digests(folder):
    return {it.relative_to(folder).as_posix(): digest(it.read_bytes()) for it in folder.rglob("*") if it.is_file()}


def tree(folder, root):
    """One digest of what a run reads of a project: the files of its folder, and the patch that changed them."""
    lines = [f"{sha} {name}" for name, sha in sorted(digests(root / folder).items())]
    fix = root / "fixes" / f"{folder}.patch"
    if fix.exists():
        lines.append(f"{digest(fix.read_bytes())} the patch")
    return digest("\n".join(lines).encode())


def unpatched(folder, files):
    """What is wrong with the patch of a folder: taken back, it has to give the files of the origin."""
    fix = FIXES / f"{folder}.patch"
    if not fix.exists():
        changed = any(before != "same" for _, before in files.values())
        return [f"{folder} is changed, and fixes/{folder}.patch is not there"] if changed else []
    with tempfile.TemporaryDirectory() as scratch:
        copy = pathlib.Path(scratch).resolve() / folder
        shutil.copytree(HERE / folder, copy)
        try:
            apply(copy, fix, "--reverse", capture_output=True)
            got = digests(copy)
        except subprocess.CalledProcessError:
            got = {}
    wrong = any(got.get(name) != (None if before == "-" else now if before == "same" else before)
                for name, (now, before) in files.items())
    return [f"fixes/{folder}.patch is not what changed {folder}: run take.py"] if wrong else []


def absent(folder):
    """The packages that a BUILD file here names and that are not here."""
    found = set()
    for build in (HERE / folder).rglob("BUILD.bazel"):
        text = "\n".join(line.partition("#")[0] for line in build.read_text(encoding="utf-8", errors="replace").splitlines())
        for package, target in LABEL.findall(text):
            if package.split("/")[0] not in ("visibility", "conditions") and not target.startswith("__"):
                if not (HERE / folder / package / "BUILD.bazel").exists():
                    found.add(package)
    return found


def lacks(origin):
    """What is wrong with `lacks`: it names each folder that was left out although something here needs it, and why."""
    named = origin.get("lacks", {})
    under = {it: [name for name in named if it == name or it.startswith(name + "/")] for it in absent(origin["folder"])}
    used = {name for names in under.values() for name in names}
    return ([f"{origin['folder']} needs //{it}, which is not here: take it, or say why in `lacks`"
             for it in sorted(under) if not under[it]]
            + [f"{origin['folder']} lacks {name} no more: take it out of `lacks`" for name in sorted(set(named) - used)])


def read_list():
    found = {}
    for line in LIST.read_text(encoding="utf-8").splitlines() if LIST.exists() else []:
        if not line.startswith("#"):
            now, before, name = line.split(" ", 2)
            folder, _, name = name.partition("/")
            found.setdefault(folder, {})[name] = (now, before)
    return found


def write_list(found):
    lines = ["# take.py writes this: the SHA-256 of a file, that of the origin's file or `same`, or `-` for one that",
             "# a patch brought, and the file."]
    for folder in sorted(found):
        lines += [f"{now} {before} {folder}/{name}" for name, (now, before) in sorted(found[folder].items())]
    LIST.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def read_results():
    return [json.loads(line) for line in RESULTS.read_text(encoding="utf-8").splitlines()] if RESULTS.exists() else []


def stale():
    """The folders with a result that was not measured on the files that are here."""
    trees, found = {}, set()
    for line in read_results():
        folder = line[0]
        if folder not in trees:
            trees[folder] = tree(folder, HERE)
        if len(line) != 7 or line[5] != trees[folder]:
            found.add(folder)
    return found


def measured():
    """How many tests and libraries of each folder are well, and with which compiler, from the results."""
    found, old = {}, stale()
    for line in read_results():
        if line[0] in old:
            continue
        folder, _, target, state, message, _, compiler = line
        passed, built, skipped, wrong, compilers = found.get(folder, (0, 0, 0, [], set()))
        if state == "passes":
            passed += int((re.findall(r"(\d+) passed", message) or ["0"])[-1])
        elif state == "compiles":
            built += 1
        elif state == "skipped":
            skipped += 1
        else:
            wrong = [*wrong, target]
        found[folder] = passed, built, skipped, wrong, compilers | {compiler}
    return found


def tests(folder, results):
    if folder not in results:
        return "Not measured for these files."
    passed, built, skipped, wrong, compilers = results[folder]
    crates = "1 library or program compiles" if built == 1 else f"{built} libraries and programs compile"
    text = f"{passed} pass, and {crates}." if passed else f"It has none that run here. {crates}."
    if skipped:
        text += f" {skipped} of its targets need something that is not here, and were not tried."
    text += f" Not well: {', '.join(f'`{it}`' for it in wrong)}." if wrong else ""
    return text + f" Measured with {', '.join(sorted(compilers))}."


def record(run, tested, compiler):
    """Puts the lines of a run in results.jsonl, each with the digest of the folder that the run read."""
    lines = [json.loads(line) for line in run.read_text(encoding="utf-8").splitlines()]
    trees = {}
    for folder in sorted({line[0] for line in lines}):
        if not (tested / folder).is_dir():
            sys.exit(f"{folder}: it is not in {tested}")
        trees[folder] = tree(folder, tested)
        if trees[folder] != tree(folder, HERE):
            print(f"{folder}: the run was on other files than these, so --check refuses it")
    kept = [line for line in read_results() if line[0] not in trees]
    kept += [[*line[:5], trees[line[0]], compiler] for line in lines]
    RESULTS.write_text("".join(json.dumps(line) + "\n" for line in sorted(kept)), encoding="utf-8", newline="\n")


def page(origins, found):
    """The part of README.md that says what is here."""
    head = README.read_text(encoding="utf-8").partition(MARK)[0]
    parts, results = [], measured()
    for origin in sorted(origins, key=lambda it: it["folder"]):
        name, files = origin["folder"], found.get(origin["folder"], {})
        changed = sorted(it for it, (_, before) in files.items() if before != "same")
        parts += [f"## [`{name}`]({name})", "", origin["what"], ""]
        parts.append(f"- **From:** [{origin['repository'].removeprefix('https://github.com/')}]({origin['repository']}), "
                     f"commit `{origin['commit'][:12]}`, by {origin['by']}")
        parts.append(f"- **Licence:** {origin['licence']}")
        parts.append(f"- **Tests with Guizo:** {tests(name, results)}")
        parts.append(f"- **What its authors prove:** {origin.get('proved') or 'Nothing.'}"
                     + (" Guizo did not check it again." if origin.get("proved") and not origin.get("checked") else ""))
        if changed:
            parts.append(f"- **Changed here:** {origin['changes']} Files: " + ", ".join(f"`{it}`" for it in changed))
        for left, why in sorted(origin.get("lacks", {}).items()):
            parts.append(f"- **Not here:** `{left}`. {why}")
        if origin.get("cryptographic"):
            parts.append("- **Experimental:** it has cryptography that nobody audited. Do not protect a secret with it.")
        parts.append("")
    return head + MARK + "\n\n" + "\n".join(parts).rstrip() + "\n"


def check(origins, found):
    problems = []
    named = {it["folder"] for it in origins}
    if len(named) != len(origins):
        problems.append("community.toml names a folder twice")
    problems += [f"files.txt and community.toml differ on {it}" for it in sorted(named ^ set(found))]
    for folder in sorted(named & set(found)):
        here, kept = digests(HERE / folder), {name: now for name, (now, _) in found[folder].items()}
        for name in sorted(set(here) | set(kept)):
            if here.get(name) != kept.get(name):
                problems.append(f"{folder}/{name} is not the file that was taken")
        problems += unpatched(folder, found[folder])
    for origin in origins:
        problems += lacks(origin)
    problems += [f"results.jsonl: what it says of {folder} is not of these files: run its tests again, and --record them"
                 for folder in sorted(stale())]
    if not problems and page(origins, found) != README.read_text(encoding="utf-8"):
        problems.append("README.md is old: run take.py")
    return problems


def swap(stage, folders):
    """Puts the folders of `stage` in place of those here, all of them or none."""
    moved = []
    try:
        for folder in folders:
            if (HERE / folder).exists():
                (HERE / folder).rename(stage / f"{folder}.old")
            moved.append(folder)
            (stage / folder).rename(HERE / folder)
    except BaseException:
        for folder in reversed(moved):
            if (HERE / folder).exists():
                (HERE / folder).rename(stage / folder)
            if (stage / f"{folder}.old").exists():
                (stage / f"{folder}.old").rename(HERE / folder)
        raise


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("clones", type=pathlib.Path, nargs="?")
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--page", action="store_true")
    parser.add_argument("--only", nargs="+", default=[])
    parser.add_argument("--record", type=pathlib.Path, metavar="RUN")
    parser.add_argument("--tested", type=pathlib.Path, metavar="DIR")
    parser.add_argument("--compiler", metavar="NAME")
    options = parser.parse_args()
    origins = tomllib.loads((HERE / "community.toml").read_text(encoding="utf-8"))["origin"]
    found = read_list()
    if options.record:
        if not options.tested or not options.compiler:
            parser.error("--record needs --tested and --compiler")
        record(options.record, options.tested.resolve(), options.compiler)
    if options.page or options.record:
        README.write_text(page(origins, found), encoding="utf-8", newline="\n")
        return 0
    if options.check:
        problems = check(origins, found)
        print("\n".join(problems) or f"{sum(map(len, found.values()))} files of {len(found)} projects are as they were taken")
        return 1 if problems else 0
    if not options.clones:
        parser.error("where are the clones?")
    selected = [it for it in origins if not options.only or it["folder"] in options.only]
    for folder in (it["folder"] for it in selected):
        kept = {name: now for name, (now, _) in found.get(folder, {}).items()}
        if (HERE / folder).exists() and digests(HERE / folder) != kept:
            sys.exit(f"{folder}: it has changes that files.txt does not know, and taking it would lose them")
    # Everything is taken beside the folders first: what fails there leaves them as they were.
    with tempfile.TemporaryDirectory(dir=HERE, prefix=".take-") as scratch:
        stage = pathlib.Path(scratch).resolve()
        for origin in selected:
            folder = origin["folder"]
            before = take(origin, options.clones.resolve(), stage)
            found[folder] = {name: (now, "same" if before.get(name) == now else before.get(name, "-"))
                             for name, now in digests(stage / folder).items()}
            print(f"{folder}: {len(found[folder])} files")
        found = {it["folder"]: found[it["folder"]] for it in origins if it["folder"] in found}
        swap(stage, [it["folder"] for it in selected])
    write_list(found)
    for origin in origins:
        for problem in lacks(origin) if origin["folder"] in found else []:
            print(f"error: {problem}")
    README.write_text(page(origins, found), encoding="utf-8", newline="\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
