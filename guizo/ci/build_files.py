# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""Reads a BUILD.bazel file without running it as Python.

The file may be from a project that nobody read. Its text is parsed, and only what such files are made of has a meaning
here: calls of rules, texts, numbers, lists, dictionaries, sums, comparisons, comprehensions and a few methods of texts
and dictionaries. All else is refused, and no attribute of a value is ever looked up by a name that the file chose
freely. The size of a value and the number of steps have a limit, so that no file takes the machine's memory or time.
"""

import ast
import operator
import re

FILE_BYTES, STEPS, SIZE = 1_000_000, 500_000, 200_000


class Refused(Exception):
    """The file has something that a BUILD.bazel file doesn't need."""


class Anything:
    """What a rule that nobody here knows returns, and the value of a name that nobody gave."""

    def __call__(self, *_, **__):
        return self

    def __add__(self, other):
        return other

    __radd__ = __add__

    def __iter__(self):
        return iter(())

    def get(self, *_):
        return self


SCALARS = (str, int, bool, type(None))
METHODS = {
    str: {"endswith", "lower", "lstrip", "partition", "removeprefix", "removesuffix", "rpartition", "rsplit", "rstrip",
          "split", "startswith", "strip", "upper"},
    dict: {"get", "items", "keys", "values"},
}
COMPARE = {ast.Eq: operator.eq, ast.NotEq: operator.ne, ast.In: lambda a, b: a in b, ast.NotIn: lambda a, b: a not in b,
           ast.Lt: operator.lt, ast.LtE: operator.le, ast.Gt: operator.gt, ast.GtE: operator.ge}
NUMBERS = {ast.Sub: operator.sub, ast.FloorDiv: operator.floordiv, ast.BitOr: operator.or_, ast.BitAnd: operator.and_,
           ast.Mult: operator.mul, ast.Mod: operator.mod}


def text_of(value):
    if isinstance(value, Anything):
        return ""
    if type(value) not in SCALARS:
        raise Refused("the text of something that is no text and no number")
    return str(value)


def numbers(*limits):
    if any(type(it) is not int or abs(it) > SIZE for it in limits):
        raise Refused("a range that is too long")
    return list(range(*limits))


FUNCTIONS = {"dict": dict, "enumerate": lambda it: list(enumerate(it)), "len": len, "list": list, "max": max, "min": min,
             "range": numbers, "reversed": lambda it: list(reversed(it)), "sorted": sorted, "str": text_of, "tuple": tuple,
             "zip": lambda *those: list(zip(*those))}


class Reader:
    """`names` holds what the file may use: a function is a rule, and anything else is a constant."""

    def __init__(self, names):
        self.names, self.steps = names, 0

    def read(self, text, title):
        if len(text) > FILE_BYTES:
            raise Refused("a file that is too long")
        for line in ast.parse(text, title).body:
            if isinstance(line, ast.Expr):
                self.value(line.value, {})
            elif isinstance(line, ast.Assign) and len(line.targets) == 1:
                self.bind(line.targets[0], self.value(line.value, {}), self.names)
            else:
                self.refuse(line)

    def refuse(self, node, why=None):
        raise Refused(f"line {getattr(node, 'lineno', '?')}: {why or type(node).__name__ + ' is not read here'}")

    def bind(self, target, given, names):
        if isinstance(target, ast.Name):
            names[target.id] = given
        elif isinstance(target, ast.Tuple) and type(given) in (list, tuple) and len(given) == len(target.elts):
            for one, it in zip(target.elts, given):
                self.bind(one, it, names)
        else:
            self.refuse(target)

    def value(self, node, local):
        self.steps += 1
        if self.steps > STEPS:
            self.refuse(node, "the file takes too many steps")
        found = getattr(self, "on_" + type(node).__name__, None)
        if not found:
            self.refuse(node)
        got = found(node, local)
        if isinstance(got, (str, list, tuple, dict)) and len(got) > SIZE:
            self.refuse(node, "a value that is too long")
        return got

    def on_Constant(self, node, _):
        return node.value if type(node.value) in SCALARS else self.refuse(node, "a constant of another kind")

    def on_Name(self, node, local):
        if node.id in local:
            return local[node.id]
        found = self.names.get(node.id, Anything())
        # A rule is only for calling. As a value it would be a way to what is behind it.
        if callable(found) and not isinstance(found, Anything):
            self.refuse(node, f"{node.id} is a rule, and not a value")
        return found

    def on_List(self, node, local):
        return [self.value(it, local) for it in node.elts]

    def on_Tuple(self, node, local):
        return tuple(self.on_List(node, local))

    def on_Dict(self, node, local):
        if None in node.keys:
            self.refuse(node, "a dictionary in a dictionary")
        return {self.value(key, local): self.value(it, local) for key, it in zip(node.keys, node.values)}

    def on_IfExp(self, node, local):
        return self.value(node.body if self.value(node.test, local) else node.orelse, local)

    def on_BoolOp(self, node, local):
        got = None
        for it in node.values:
            got = self.value(it, local)
            if bool(got) == isinstance(node.op, ast.Or):
                break
        return got

    def on_UnaryOp(self, node, local):
        got = self.value(node.operand, local)
        if isinstance(node.op, ast.Not):
            return not got
        return -got if isinstance(node.op, ast.USub) and type(got) is int else self.refuse(node)

    def on_Compare(self, node, local):
        left = self.value(node.left, local)
        for kind, other in zip(node.ops, node.comparators):
            right = self.value(other, local)
            if type(kind) not in COMPARE:
                self.refuse(node)
            if not COMPARE[type(kind)](left, right):
                return False
            left = right
        return True

    def on_Subscript(self, node, local):
        home, at = self.value(node.value, local), self.value(node.slice, local)
        return home[at] if type(home) in (str, list, tuple, dict) else self.refuse(node)

    def on_BinOp(self, node, local):
        left, right, kind = self.value(node.left, local), self.value(node.right, local), type(node.op)
        if kind is ast.Add:
            return left + right
        if kind is ast.BitOr and type(left) is dict and type(right) is dict:
            return left | right
        if type(left) is int and type(right) is int and max(abs(left), abs(right)) < 1 << 64:
            if kind in NUMBERS:
                return NUMBERS[kind](left, right)
            if kind is ast.LShift and right < 64:
                return left << right
        if kind is ast.Mod and type(left) is str:
            return self.filled(node, left, right if type(right) is tuple else (right,))
        if kind is ast.Mult and type(left) in (str, list) and type(right) is int and len(left) * right <= SIZE:
            return left * right
        return self.refuse(node)

    def filled(self, node, form, parts):
        """`form % parts`, with no widths: one could ask for a text of a gigabyte."""
        pieces, parts = re.split("(%.)", form, flags=re.S), list(parts)
        for at in range(1, len(pieces), 2):
            if pieces[at] in ("%s", "%d") and parts:
                pieces[at] = text_of(parts.pop(0))
            elif pieces[at] == "%%":
                pieces[at] = "%"
            else:
                self.refuse(node, "a form that is not %s or %d, or has too few values")
        return self.refuse(node, "more values than the form has places") if parts else "".join(pieces)

    def on_ListComp(self, node, local):
        return [self.value(node.elt, inner) for inner in self.rounds(node.generators, local)]

    def on_DictComp(self, node, local):
        return {self.value(node.key, it): self.value(node.value, it) for it in self.rounds(node.generators, local)}

    def rounds(self, generators, local):
        if not generators:
            yield local
            return
        first, *rest = generators
        for it in self.value(first.iter, local):
            inner = dict(local)
            self.bind(first.target, it, inner)
            if all(self.value(test, inner) for test in first.ifs):
                yield from self.rounds(rest, inner)

    def on_Attribute(self, node, local):
        # Like `TOOL.data`, where a rule file that nobody read gave TOOL.
        home = self.value(node.value, local)
        return home if isinstance(home, Anything) else self.refuse(node, f"the attribute {node.attr} is not read here")

    def on_Call(self, node, local):
        words, named = [self.value(it, local) for it in node.args], {}
        for it in node.keywords:
            given = self.value(it.value, local)
            if it.arg is None and type(given) is not dict:
                self.refuse(node, "** of something that is no dictionary")
            named.update(given if it.arg is None else {it.arg: given})
        if isinstance(node.func, ast.Attribute):
            home, name = self.value(node.func.value, local), node.func.attr
            if isinstance(home, Anything):
                return home
            if named or name not in METHODS.get(type(home), ()):
                self.refuse(node, f"the method {name} is not read here")
            got = getattr(home, name)(*words)
            return got if type(home) is str or name == "get" else list(got)
        if not isinstance(node.func, ast.Name) or node.func.id in local:
            self.refuse(node, "a call of something that is no rule")
        name = node.func.id
        if name in self.names:
            rule = self.names[name]
            return rule(*words, **named) if callable(rule) else self.refuse(node, f"{name} is no rule")
        if name in FUNCTIONS and not (named and name != "dict"):
            return FUNCTIONS[name](*words, **named)
        return Anything()
