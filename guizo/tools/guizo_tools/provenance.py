# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Provenance guard: keeps the fork honest about what it changed in upstream files.

The fork keeps its own material under a few owned paths. Everything else came from the upstream
base commit. This guard fails when:

- a file outside the owned paths differs from the base and the policy file does not declare it;
- the policy declares a divergence that does not exist (a stale entry);
- an owned path already existed upstream (an upstream file may not be relabelled as ours);
- a modified upstream file lost a copyright or licence line that the base had;
- a modified upstream file lacks the notice that says the fork changed it (Apache-2.0, section 4b);
- a licence or notice file was deleted, or lost any of its original lines.

A second commit may stand between the base and the fork: `core_commit`, the core that another fork of the same base made
and this one took over whole. Then the policy declares what differs from both. A file with the bytes of the core is the
work of that fork, and `core_origin` says where it is from; the commit has to be in the history, so that everybody can
compare. The notices of the base are kept in every file, whoever changed it.

It is an engineering check, not legal advice.
"""

from __future__ import annotations

import posixpath
import re
import subprocess
import tomllib
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from . import lists

KINDS = frozenset({"added", "modified", "deleted"})
_STATUS = {"A": "added", "M": "modified", "D": "deleted", "T": "modified"}
# After a word, `(c)` is the argument of a call or of an attribute, as in `repr(C)`, and not the sign.
_NOTICE_LINE = re.compile(r"copyright|spdx-license-identifier|(?<!\w)\(c\)|©", re.IGNORECASE)
# In what another fork wrote anew, a line of text or of a script may have the word or the sign in its middle.
_NOTICE_START = re.compile(r"\W*(copyright|spdx-license-identifier|\(c\)\s*\d|©)", re.IGNORECASE)
_CODES = re.compile(r"antt/docs/elaborator/codes/([A-Z][A-Za-z]+)(?:-[a-z]-[a-z])?\.md")
_PROTECTED_NAME = re.compile(r"^(licen[cs]e|notice|copying|copyright|patents)([.-].*)?$", re.IGNORECASE)


@dataclass(frozen=True)
class Divergence:
    path: str
    kind: str
    reason: str


@dataclass(frozen=True)
class Policy:
    base_tag: str
    base_commit: str
    owned: tuple[str, ...]
    marker: str
    divergences: tuple[Divergence, ...]
    core_commit: str = ""
    core_origin: str = ""


def paths_of(item: dict) -> list[str]:
    """The files of one [[divergence]]: `path` names one, and `paths` several that differ for one reason."""
    return item["paths"] if "paths" in item else [item["path"]]


def reasons_of(document: dict) -> dict[str, str]:
    """Why each file differs from the base, as the policy says it."""
    return {path: item["reason"] for item in document.get("divergence", []) for path in paths_of(item)}


def parse_policy(document: object) -> tuple[Policy | None, list[str]]:
    """Checks the policy file's shape."""
    errors: list[str] = []
    if not isinstance(document, dict):
        return None, ["the policy is not a TOML table"]
    if document.get("schema") != 1:
        errors.append("schema must be 1")
    text = {}
    for key in ("base_tag", "base_commit", "modification_marker"):
        value = document.get(key)
        if not isinstance(value, str) or not value.strip():
            errors.append(f"{key} must be a non-empty string")
        text[key] = value if isinstance(value, str) else ""
    if text["base_commit"] and not re.fullmatch(r"[0-9a-f]{40}", text["base_commit"]):
        errors.append("base_commit must be a full commit id")
    core, origin = document.get("core_commit", ""), document.get("core_origin", "")
    if (core or origin) and not (re.fullmatch(r"[0-9a-f]{40}", str(core)) and re.match(r"https://\S+/[0-9a-f]{40}$", str(origin))):
        errors.append("core_commit must be a full commit id, and core_origin the address of the commit that it was taken from")
    owned = document.get("owned")
    if not isinstance(owned, list) or not owned or not all(isinstance(item, str) and item for item in owned):
        errors.append("owned must be a non-empty list of paths")
        owned = []
    for item in owned:
        if item.startswith("/") or ".." in item.split("/"):
            errors.append(f"owned path {item!r} must be relative and may not climb")
    divergences: list[Divergence] = []
    seen: set[str] = set()
    for position, item in enumerate(document.get("divergence", []), start=1):
        if not isinstance(item, dict) or set(item) not in ({"path", "kind", "reason"}, {"paths", "kind", "reason"}):
            errors.append(f"divergence {position}: needs exactly the keys kind, reason, and either path or paths")
            continue
        if not isinstance(item.get("paths", [""]), list) or not paths_of(item):
            errors.append(f"divergence {position}: paths must be a list, and not an empty one")
            continue
        if not all(isinstance(text, str) and text.strip() for text in (*paths_of(item), item["kind"], item["reason"])):
            errors.append(f"divergence {position}: each path, kind and reason must be non-empty strings")
            continue
        if item["kind"] not in KINDS:
            errors.append(f"divergence {position}: kind {item['kind']!r} is not one of {sorted(KINDS)}")
        for path in paths_of(item):
            if path in seen:
                errors.append(f"divergence {position}: {path} is declared twice")
            seen.add(path)
            divergences.append(Divergence(path, item["kind"], item["reason"]))
    if errors:
        return None, errors
    marker = text["modification_marker"]
    return Policy(text["base_tag"], text["base_commit"], tuple(owned), marker, tuple(divergences), core, origin), []


def load_policy(path: Path) -> tuple[Policy | None, list[str]]:
    try:
        document = lists.read(path)
    except (OSError, tomllib.TOMLDecodeError, lists.Unfit) as problem:
        return None, [f"{path.name}: {problem}"]
    return parse_policy(document)


def is_owned(path: str, owned: tuple[str, ...]) -> bool:
    """An owned entry that ends in a slash is a folder; any other is one file."""
    return any(path.startswith(entry) if entry.endswith("/") else path == entry for entry in owned)


def notice_of(path: str, text: Callable[[str], str], existed_at_base: Callable[[str], bool]) -> str:
    """The text that has the notice of a modified file. What the compiler has to print for a program that it refuses, and
    what a program has to print, are compared byte for byte, so such a file has no room for one. Its notice stands in the
    program beside it, or in the `check.sh` beside it, which does the comparison. A file with the plain name `stdout` is
    for a program of many files, and its notice stands in the `BUILD.bazel` beside it, which names them all and does the
    comparison. The program may be a symbolic link, which git keeps as the path that it leads to.

    The reports of the tests of the test runner stand one folder below the `check.sh` that compares them, so the notice
    of a `report.txt` or a `locations.txt` with neither a program nor a `check.sh` beside it stands in that one.

    A project file of AnTT is JSON, which has no comments, and AnTT warns of a key that it does not know. So its notice
    stands in the `BUILD.bazel` beside it too.

    A page of codes is made from the declarations of AnTT, and a test of upstream's fails when it differs from what they
    make. So its notice stands with the declarations: `Scope-d-l.md` is made from
    `matter/scope.rs`.

    What several programs print together on Windows is compared with the output of the `run.cmd` beside it, and the notice
    stands there."""
    made = _CODES.fullmatch(path)
    if made:
        kind = re.sub(r"(?<!^)(?=[A-Z])", "_", made[1]).lower()
        return text(f"antt/crates/antt-elab/src/matter/{kind}.rs")
    stem, end = posixpath.splitext(path)
    program = stem + ".rt"
    if not existed_at_base(program) and existed_at_base(stem + ".rs"):
        program = stem + ".rs"
    if path.endswith("/expected.txt"):
        program = posixpath.join(posixpath.dirname(path), "src/main.rt")
    check = posixpath.join(posixpath.dirname(path), "check.sh")
    if end == ".txt" and not existed_at_base(program) and existed_at_base(check):
        program = check
    commands = posixpath.join(posixpath.dirname(path), "run.cmd")
    if path.endswith("/expected.txt") and not existed_at_base(program) and existed_at_base(commands):
        program = commands
    above = posixpath.join(posixpath.dirname(posixpath.dirname(path)), "check.sh")
    if path.endswith(("/report.txt", "/locations.txt")) and not existed_at_base(program) and existed_at_base(above):
        program = above
    if path.endswith(("/stdout", "/antt-project.json")):
        return text(posixpath.join(posixpath.dirname(path), "BUILD.bazel"))
    if end not in (".stderr", ".stdout") and not (end == ".txt" and existed_at_base(program)):
        return text(path)
    said = text(program)
    if said.startswith("../") and "\n" not in said:
        said = text(posixpath.normpath(posixpath.join(posixpath.dirname(program), said)))
    return said


def is_protected(path: str) -> bool:
    """Licence and notice files, which may only grow."""
    return bool(_PROTECTED_NAME.match(path.rsplit("/", 1)[-1]))


def _is_subsequence(needle: list[str], haystack: list[str]) -> bool:
    remaining = iter(haystack)
    return all(line in remaining for line in needle)


def lost_notice_lines(base_text: str, head_text: str) -> list[str]:
    """The copyright and licence lines of the base that the new text no longer has."""
    kept = {line.strip() for line in head_text.splitlines()}
    lost = []
    for line in base_text.splitlines():
        if _NOTICE_LINE.search(line) and line.strip() not in kept:
            lost.append(line.strip())
    return lost


def check(
    policy: Policy,
    changes: dict[str, str],
    base_text: Callable[[str], str],
    head_text: Callable[[str], str],
    existed_at_base: Callable[[str], bool],
) -> list[str]:
    """The pure part of the guard.

    `changes` maps each path that differs from the base to added, modified or deleted.
    The three functions read file contents and the base tree, so tests can pass plain dictionaries.
    """
    problems: list[str] = []
    declared = {item.path: item for item in policy.divergences}

    for path in sorted(changes):
        kind = changes[path]
        if is_owned(path, policy.owned):
            if kind != "added" or existed_at_base(path):
                problems.append(f"{path}: an owned path may not exist upstream, but it does (it is {kind})")
            continue
        entry = declared.get(path)
        if entry is None:
            problems.append(f"{path}: {kind} upstream file that the policy does not declare")
            continue
        if entry.kind != kind:
            problems.append(f"{path}: declared as {entry.kind}, but it is {kind}")
            continue
        if kind == "deleted":
            if is_protected(path):
                problems.append(f"{path}: a licence or notice file may not be deleted")
            continue
        if kind == "added":
            continue
        before, after = base_text(path), head_text(path)
        for line in lost_notice_lines(before, after):
            problems.append(f"{path}: lost the notice line {line!r}")
        if policy.marker not in notice_of(path, head_text, existed_at_base):
            problems.append(f"{path}: modified without the notice {policy.marker!r}")
        if is_protected(path) and not _is_subsequence(before.splitlines(), after.splitlines()):
            problems.append(f"{path}: a licence or notice file may only gain lines")

    for path, entry in sorted(declared.items()):
        if is_owned(path, policy.owned):
            problems.append(f"{path}: declared as a divergence, but it is under an owned path")
        elif path not in changes:
            problems.append(f"{path}: declared as {entry.kind}, but it does not differ from the base")
    return problems


def of_the_fork(from_base: dict[str, str], from_core: dict[str, str]) -> dict[str, str]:
    """What differs from the base and from the core too, and how it differs from the core."""
    return {path: kind for path, kind in from_core.items() if path in from_base}


def check_notices(changes: dict[str, str], base_text: Callable[[str], str], head_text: Callable[[str], str]) -> list[str]:
    """The notices of the base that the core lost, in the files that the fork left as the core has them."""
    problems = []
    for path, kind in sorted(changes.items()):
        if kind == "deleted" and is_protected(path):
            problems.append(f"{path}: a licence or notice file may not be deleted")
        if kind == "modified":
            lost = lost_notice_lines(base_text(path), head_text(path))
            problems += [f"{path}: lost the notice line {line!r}" for line in lost if _NOTICE_START.match(line)]
    return problems


def _git(root: Path, *arguments: str) -> str:
    done = subprocess.run(["git", "-C", str(root), *arguments], capture_output=True, check=False)
    if done.returncode != 0:
        raise RuntimeError(f"git {' '.join(arguments)}: {done.stderr.decode('utf-8', 'replace').strip()[:300]}")
    return done.stdout.decode("utf-8", "replace")


def git_changes(root: Path, base: str, head: str | None) -> dict[str, str]:
    """The paths that differ from the base. With no head, the working tree and untracked files count."""
    arguments = ["diff", "--name-status", "--no-renames", "-z", base]
    if head:
        arguments.append(head)
    fields = _git(root, *arguments).split("\0")
    changes: dict[str, str] = {}
    for index in range(0, len(fields) - 1, 2):
        status, path = fields[index], fields[index + 1]
        changes[path] = _STATUS.get(status[:1], "modified")
    if not head:
        for path in _git(root, "ls-files", "--others", "--exclude-standard", "-z").split("\0"):
            if path:
                changes.setdefault(path, "added")
    return changes


def run(root: Path, policy: Policy, head: str | None) -> list[str]:
    """Runs the guard against a repository."""
    resolved = _git(root, "rev-parse", "--verify", f"{policy.base_tag}^{{commit}}").strip()
    if resolved != policy.base_commit:
        return [f"the tag {policy.base_tag} points at {resolved}, the policy says {policy.base_commit}"]

    if policy.core_commit:
        above = ["git", "-C", str(root), "merge-base", "--is-ancestor", policy.core_commit, head or "HEAD"]
        if subprocess.run(above, capture_output=True, check=False).returncode:
            return [f"the core {policy.core_commit} is not in the history, so nobody can compare with it"]

    # One git answers for every file. A git for each file is some five hundred processes, which a busy machine feels.
    with subprocess.Popen(["git", "-C", str(root), "cat-file", "--batch"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as git:
        read: dict[str, bytes | None] = {}

        def blob(commit: str, path: str) -> bytes | None:
            """The bytes of a file in a commit, or nothing where git does not have it."""
            name = f"{commit}:{path}"
            if name not in read:
                git.stdin.write(name.encode("utf-8") + b"\n")
                git.stdin.flush()
                answer = git.stdout.readline().split()
                if len(answer) == 3 and answer[1] == b"blob" and answer[2].isdigit():
                    read[name] = git.stdout.read(int(answer[2]))
                    git.stdout.read(1)
                elif answer and answer[-1] == b"missing":
                    read[name] = None
                else:
                    raise RuntimeError(f"git cat-file: {name}: {b' '.join(answer).decode('utf-8', 'replace')[:300]}")
            return read[name]

        def text(commit: str, path: str) -> str:
            found = blob(commit, path)
            if found is None:
                raise RuntimeError(f"git has no {commit}:{path}")
            return found.decode("utf-8", "replace")

        def head_text(path: str) -> str:
            return text(head, path) if head else (root / path).read_text(encoding="utf-8", errors="replace")

        old, problems = policy.core_commit or policy.base_commit, []
        changes = git_changes(root, policy.base_commit, head)
        if policy.core_commit:
            ours = of_the_fork(changes, git_changes(root, policy.core_commit, head))
            left = {path: kind for path, kind in changes.items() if path not in ours and not is_owned(path, policy.owned)}
            problems = check_notices(left, lambda path: text(policy.base_commit, path), head_text)
            changes = ours
        problems += check(policy, changes, lambda path: text(old, path), head_text, lambda path: blob(old, path) is not None)
        git.stdin.close()
    return problems
