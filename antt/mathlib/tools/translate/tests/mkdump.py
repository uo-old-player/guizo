# Copyright 2026 Onyx Box
# SPDX-License-Identifier: Apache-2.0

"""Writes small dumps in the format of translate/src/env.rs, so that the translator can be tested without Lean.

A term is a tuple: ("var", k), ("const", name, levels), ("app", f, x), ("lam"|"pi", binder, type, body[, kind]), ("sort", level),
("proj", structure, index, term), ("nat", n). A level is 0, ("succ", l), ("max", a, b), ("imax", a, b) or a parameter's name.
"""

import struct

APP, VAR, CONST, SORT, LAM, PI, LET, PROJ, NAT, STR, LZERO, LSUCC, LMAX, LIMAX, LPARAM, LIST = range(16)
MAGIC = 0x31504D55444E4C


def app(f, *xs):
    for x in xs:
        f = ("app", f, x)
    return f


def const(name, *levels):
    return ("const", name, levels)


def var(k):
    return ("var", k)


def bind(kind, binders, body):
    """binders: (name, type) or (name, type, 1 for an implicit one), the outermost first."""
    for name, ty, *mode in reversed(binders):
        body = (kind, name, ty, body, *(mode or [0]))
    return body


def pi(binders, body):
    return bind("pi", binders, body)


def lam(binders, body):
    return bind("lam", binders, body)


class Dump:
    def __init__(self):
        self.names, self.ids = [""], {"": 0}
        self.cells, self.decls, self.order = [(0, 0)] * 4, [], []
        self.modules = []

    def name(self, s):
        if s not in self.ids:
            self.ids[s] = len(self.names)
            self.names.append(s)
        return self.ids[s]

    def term(self, e):
        seg, done = [(0, 0)], {}

        def put(tag, a, b, *more):
            at = len(seg)
            words = [tag << 28 | a, b, *more]
            words += [0] * (len(words) % 2)
            seg.extend(zip(words[::2], words[1::2]))
            return at

        def level(l):
            key = ("level", l)
            if key not in done:
                if l == 0:
                    done[key] = put(LZERO, 0, 0)
                elif isinstance(l, str):
                    done[key] = put(LPARAM, self.name(l), 0)
                elif l[0] == "succ":
                    done[key] = put(LSUCC, level(l[1]), 0)
                else:
                    a, b = level(l[1]), level(l[2])
                    done[key] = put(LMAX if l[0] == "max" else LIMAX, a, b)
            return done[key]

        def words(tag, n, ws):
            ws = list(ws)
            return put(tag, n, *(ws or [0]))

        def go(e):
            if e in done:
                return done[e]
            k = e[0]
            if k == "var":
                r = put(VAR, e[1], 0)
            elif k == "const":
                r = put(CONST, self.name(e[1]), words(LIST, len(e[2]), [level(l) for l in e[2]]))
            elif k == "app":
                a, b = go(e[1]), go(e[2])
                r = put(APP, a, b)
            elif k in ("lam", "pi"):
                a, b = go(e[2]), go(e[3])
                r = put(LAM if k == "lam" else PI, a, b, self.name(e[1]), e[4])
            elif k == "sort":
                r = put(SORT, level(e[1]), 0)
            elif k == "proj":
                r = put(PROJ, go(e[3]), self.name(e[1]), e[2], 0)
            elif k == "nat":
                n, ws = e[1], []
                while n:
                    ws.append(n & 0xFFFFFFFF)
                    n >>= 32
                r = words(NAT, len(ws), ws)
            done[e] = r
            return r

        root = go(e)
        seg[0] = (root, len(seg))
        at = len(self.cells)
        self.cells += seg
        return at

    def module(self, name):
        self.modules.append(name)

    def add(self, name, levels, ty, kind, red=3, flags=0, proj=None, range_=None):
        """kind: the words after the flags. red: 0 reducible to 4 irreducible, 3 being the usual one."""
        i = self.name(name)
        flags |= red | (proj is not None) << 10 | (range_ is not None) << 11
        d = [i, len(self.modules) - 1, len(levels), *map(self.name, levels), self.term(ty), flags]
        if proj:
            ctor, params, index = proj
            d += [self.name(ctor), params, index, 0]
        d += range_ or []
        self.decls += d + kind
        self.order.append(i)

    def theorem(self, name, levels, ty, value):
        self.add(name, levels, ty, [2, self.term(value)], range_=[1, 1])

    def define(self, name, levels, ty, value, height=1, abbrev=False, **more):
        self.add(name, levels, ty, [4, self.term(value), 1 if abbrev else height + 2], range_=[1, 1], **more)

    def axiom(self, name, levels, ty):
        self.add(name, levels, ty, [0], range_=[1, 1])

    def inductive(self, name, levels, ty, params, indices, ctors, rec, recursive=False, fields=None):
        """ctors: (name, type, number of fields). rec: (levels, type, k, the right side of each rule)."""
        ids = [self.name(c[0]) for c in ctors]
        kind = [5, params, indices, 1, self.name(name), len(ids), *ids, 0, recursive | (fields is not None) << 2]
        if fields is not None:
            kind += [len(fields), *map(self.name, fields)]
        self.add(name, levels, ty, kind)
        for k, (c, t, n) in enumerate(ctors):
            self.add(c, levels, t, [6, self.name(name), k, params, n])
        ls, t, is_k, rules = rec
        kind = [7, 1, self.name(name), params, indices, 1, len(ctors), int(is_k), self.name(name), len(rules)]
        for (c, _, n), rhs in zip(ctors, rules):
            kind += [self.name(c), n, self.term(rhs)]
        self.add(name + ".rec", ls, t, kind)

    def write(self, path):
        def section(words):
            words = words + [0] * (len(words) % 2)
            return list(zip(words[::2], words[1::2]))

        mods = [len(self.modules)]
        for m in self.modules:
            mods += [self.name(m), 0]
        at_decls = len(self.cells)
        cells = self.cells + section(mods + self.decls + [0])
        at_order = len(cells)
        cells += section([len(self.order), *self.order])
        at_names = len(cells)
        text, ends = b"", []
        for s in self.names:
            text += s.encode()
            ends.append(len(text))
        header = struct.pack("<4Q", MAGIC, at_decls, at_order, at_names)
        body = b"".join(struct.pack("<2I", *c) for c in cells[4:])
        names = struct.pack(f"<{len(ends) + 1}I", len(ends), *ends) + text
        with open(path, "wb") as f:
            f.write(header + body + names + b"\0" * 8)


PROP = ("sort", 0)
TYPE = ("sort", ("succ", 0))
NATS = const("Nat")
ONE = ("succ", 0)


def eq(ty, a, b, level=ONE):
    return app(const("Eq", level), ty, a, b)


def refl(ty, a, level=ONE):
    return app(const("Eq.refl", level), ty, a)


def lean():
    """A dump with Lean's own Eq and Nat, as Init.Prelude declares them."""
    d = Dump()
    d.module("Init.Prelude")
    s, m = ("sort", "u_1"), ("sort", "u")
    e = lambda t, a, b: app(const("Eq", "u_1"), t, a, b)
    motive = pi([("a✝", var(1)), ("t", e(var(2), var(1), var(0)))], m)
    d.inductive(
        "Eq", ["u_1"], pi([("α", s, 1), ("a✝", var(0)), ("a✝¹", var(1))], PROP), 2, 1,
        [("Eq.refl", pi([("α", s, 1), ("a", var(0))], e(var(1), var(0), var(0))), 0)],
        (["u", "u_1"],
         pi([("α", s, 1), ("a✝", var(0), 1), ("motive", motive, 1),
             ("refl", app(var(0), var(1), app(const("Eq.refl", "u_1"), var(2), var(1)))),
             ("a✝¹", var(3), 1), ("t", e(var(4), var(3), var(0)))], app(var(3), var(1), var(0))),
         True,
         [lam([("α", s), ("a✝", var(0)), ("motive", motive),
               ("refl", app(var(0), var(1), app(const("Eq.refl", "u_1"), var(2), var(1))))], var(0))]))
    step = pi([("n", NATS), ("n_ih", app(var(2), var(0)))], app(var(3), app(const("Nat.succ"), var(1))))
    head = [("motive", pi([("t", NATS)], m), 1), ("zero", app(var(0), const("Nat.zero"))), ("succ", step)]
    d.inductive(
        "Nat", [], TYPE, 0, 0, [("Nat.zero", NATS, 0), ("Nat.succ", pi([("n", NATS)], NATS), 1)],
        (["u"], pi(head + [("t", NATS)], app(var(3), var(0))), False,
         [lam(head, var(1)),
          lam(head + [("n", NATS)], app(var(1), var(0), app(const("Nat.rec", "u"), var(3), var(2), var(1), var(0))))]),
        recursive=True)
    return d


def sizes(d):
    """Adds Lean's own UInt8.size to UInt64.size, and what they use, as Init.Prelude declares them."""
    u = ("sort", ("succ", "u"))
    of = lambda t, n: app(const("OfNat", "u"), t, n)
    mk = lambda *xs: app(const("OfNat.mk", "u"), *xs)
    motive = pi([("t", of(var(1), var(0)))], ("sort", "u_1"))
    head = [("α", u, 1), ("x✝", NATS, 1), ("motive", motive, 1), ("mk", pi([("ofNat", var(2))], app(var(1), mk(var(3), var(2), var(0)))))]
    d.inductive(
        "OfNat", ["u"], pi([("α", u), ("x✝", NATS)], u), 2, 0,
        [("OfNat.mk", pi([("α", u, 1), ("x✝", NATS, 1), ("ofNat", var(1))], of(var(2), var(1))), 1)],
        (["u_1", "u"], pi(head + [("t", of(var(3), var(2)))], app(var(2), var(0))), False,
         [lam(head + [("ofNat", var(3))], app(var(1), var(0)))]), fields=["ofNat"])
    args = [("α", u, 1), ("x✝", NATS), ("self", of(var(1), var(0)), 3)]
    d.define("OfNat.ofNat", ["u"], pi(args, var(2)), lam(args, ("proj", "OfNat", 0, var(0))), abbrev=True, red=0, proj=("OfNat.mk", 2, 0))
    nat = lambda n: app(const("OfNat", 0), NATS, n)
    d.define("instOfNatNat", [], pi([("n", NATS)], nat(var(0))), lam([("n", NATS)], app(const("OfNat.mk", 0), NATS, var(0), var(0))), abbrev=True, red=1, flags=1 << 4)
    for k in (8, 16, 32, 64):
        d.define(f"UInt{k}.size", [], NATS, numeral(2**k), abbrev=True, red=0)


def numeral(n):
    """n as Lean's elaborator writes it."""
    return app(const("OfNat.ofNat", 0), NATS, ("nat", n), app(const("instOfNatNat"), ("nat", n)))
