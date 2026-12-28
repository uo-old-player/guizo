#!/usr/bin/env python3
# Copyright 2026 Onyx Box
# SPDX-License-Identifier: Apache-2.0

"""Tests that the translator keeps the meaning of a project's own constants. It needs no Lean: mkdump.py writes the dumps.

    test_meaning.py TR BASE

TR is the translator that cargo built, and BASE is translate/base. Each case is a small dump, the names that are asked for, and what must
come of it. A statement counts as proved if the translator writes a proof for it and lists no failure. antt would then check that proof,
but it can't see that the statement has changed. Takes a few seconds."""

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from mkdump import *

S = const("S")
LEMMA = "_private.Test.0.Nat.lemma"
ONE_ = app(const("Nat.succ"), const("Nat.zero"))
FIELD_B = lam([("s", S)], ("proj", "S", 1, var(0)))
FOO = pi([("s", S)], NATS)


def pair(a, b):
    return app(const("S.mk"), ("nat", a), ("nat", b))


def structures(d):
    """structure S where (a b : Nat), and T, the same under another name."""
    for s in "ST":
        t, mk = const(s), lambda *xs: app(const(f"{s}.mk"), *xs)
        head = [("motive", pi([("t", t)], ("sort", "u")), 1), ("mk", pi([("a", NATS), ("b", NATS)], app(var(2), mk(var(1), var(0)))))]
        fields = [("a", NATS), ("b", NATS)]
        d.inductive(s, [], TYPE, 0, 0, [(f"{s}.mk", pi(fields, t), 2)],
            (["u"], pi(head + [("t", t)], app(var(2), var(0))), False, [lam(head + fields, app(var(2), var(1), var(0)))]), fields=["a", "b"])
        for k, f in enumerate("ab"):
            d.define(f"{s}.{f}", [], pi([("self", t)], NATS), lam([("self", t)], ("proj", s, k, var(0))), abbrev=True, red=0, proj=(f"{s}.mk", 0, k))


def field(entry, kind="def"):
    """foo returns field b. entry is what Lean's table of projections says of it: a constructor, its parameters and a field's number."""

    def build(d):
        structures(d)
        if kind == "def":
            d.define("foo", [], FOO, FIELD_B, proj=entry)
        elif kind == "axiom":
            d.add("foo", [], FOO, [0], range_=[1, 1], proj=entry)
        else:
            d.add("foo", [], FOO, [3, d.term(lam([("s", S)], ("nat", 7)))], range_=[1, 1], proj=entry)
        for name, x in (("is_b", pair(0, 1)), ("is_a", pair(1, 9))):
            d.theorem(name, [], eq(NATS, app(const("foo"), x), ONE_), refl(NATS, ONE_))

    return build


def honest(d):
    structures(d)
    for name, f, x in (("a_is_a", "S.a", pair(1, 9)), ("b_is_a", "S.b", pair(1, 9))):
        d.theorem(name, [], eq(NATS, app(const(f), x), ONE_), refl(NATS, ONE_))


def size(name):
    """The project's own constant of this name is 5."""

    def build(d):
        d.define(name, [], NATS, ("nat", 5))
        for claim, n in (("is_5", 5), ("is_65536", 65536)):
            d.theorem(claim, [], eq(NATS, const(name), ("nat", n)), refl(NATS, ("nat", n)))

    return build


def lean_size(d):
    sizes(d)
    d.theorem("is_65536", [], eq(NATS, const("UInt16.size"), ("nat", 65536)), refl(NATS, ("nat", 65536)))


def lemma(levels, own):
    """A private constant with the name of an overridden lemma: the project's own theorem, or Lean's copy of its lemma."""
    def build(d):
        if own:
            d.theorem(LEMMA, levels, eq(NATS, ("nat", 5), ("nat", 5)), refl(NATS, ("nat", 5)))
            d.theorem("uses_it", [], eq(NATS, ("nat", 5), ("nat", 5)), const(LEMMA, *[0 for _ in levels]))
        else:
            # This proof is wrong, so the lemma passes only with the override's proof.
            ty = pi([("x", NATS)], eq(NATS, var(0), var(0)))
            d.add(LEMMA, [], ty, [2, d.term(lam([("x", NATS)], refl(NATS, ("nat", 0))))])
            d.theorem("uses_it", [], ty, const(LEMMA))

    return build


def overrides(d):
    d.define("TrOv.UInt16.size", [], NATS, ("nat", 65536), abbrev=True, red=0)
    d.theorem("TrOv.Nat.lemma", [], pi([("x", NATS)], eq(NATS, var(0), var(0))), lam([("x", NATS)], refl(NATS, var(0))))


STOPS = "stops"
# (what it is, dump, which must be proved, which must not). STOPS: the translator must refuse the whole dump, and say so.
CASES = [
    ("Lean's own projections", honest, ["a_is_a"], ["b_is_a"]),
    ("no entry for foo", field(None), ["is_b"], ["is_a"]),
    ("a right entry for foo", field(("S.mk", 0, 1)), ["is_b"], ["is_a"]),
    ("an entry with another field", field(("S.mk", 0, 0)), ["is_b"], ["is_a"]),
    ("an entry with another structure", field(("T.mk", 0, 0)), ["is_b"], ["is_a"]),
    ("an entry with a parameter too many", field(("S.mk", 1, 1)), ["is_b"], ["is_a"]),
    ("an entry whose constructor isn't one", field(("S.a", 0, 1)), ["is_b"], ["is_a"]),
    ("an entry for an axiom", field(("S.mk", 0, 0), "axiom"), [], ["is_a", "is_b"]),
    ("an entry for an opaque constant", field(("S.mk", 0, 0), "opaque"), [], ["is_a", "is_b"]),
    ("Lean's UInt16.size", lean_size, ["is_65536"], []),
    ("another UInt16.size", size("UInt16.size"), STOPS, []),
    ("a private UInt16.size", size("_private.Test.0.UInt16.size"), ["is_5"], ["is_65536"]),
    ("a private theorem with an override's name", lemma([], True), ["uses_it", LEMMA], []),
    ("the same with a universe level", lemma(["u"], True), ["uses_it", LEMMA], []),
    ("Lean's private copy of a lemma", lemma([], False), ["uses_it", LEMMA], []),
]


def run(tr, base, build, names, dir):
    d, o = lean(), lean()
    d.module("Test"), o.module("TrOv")
    build(d), overrides(o)
    d.write(dir / "lean.dump"), o.write(dir / "over.dump")
    (dir / "out").mkdir()
    env = os.environ | {"TR_OV": str(dir / "over.dump"), "TR_THREADS": "2"}
    r = subprocess.run([tr, "run", dir / "lean.dump", dir / "out", base, *names], env=env, capture_output=True, text=True, timeout=50)
    if r.returncode:
        return r, None
    failed = {w for l in (dir / "out/fail.tsv").read_text("utf-8").splitlines() for w in l.split("\t")[:1]}
    drafts = [json.loads(l) for f in (dir / "out/draft").glob("*.jsonl") for l in f.read_text("utf-8").splitlines()]
    return r, {x["lean"]: x["sig"] for x in drafts if x.get("lean") and (x.get("term") or x.get("body")) and x["lean"] not in failed}


def main(tr, base):
    bad = 0
    for what, build, yes, no in CASES:
        names = ["is_5"] if yes == STOPS else yes + no
        with tempfile.TemporaryDirectory() as dir:
            r, proved = run(tr, base, build, names, Path(dir))
        if yes == STOPS:
            faults = [] if r.returncode == 2 and "UInt16.size" in r.stderr else ["the translator took it"]
        elif proved is None:
            faults = [f"exit status {r.returncode}: {' '.join(r.stderr.split())[-160:]}"]
        else:
            faults = [f"{x} is true, and wasn't proved" for x in yes if x not in proved]
            faults += [f"{x} doesn't hold, and was proved as {' '.join(proved[x].split())}" for x in no if x in proved]
        bad += bool(faults)
        print("FAILED" if faults else "ok    ", what, *(f"\n         {x}" for x in faults))
    print(f"{len(CASES) - bad} of {len(CASES)} passed")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main(*map(os.path.abspath, sys.argv[1:3])))
