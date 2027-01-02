# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
"""The two halves of a crate that `rustc` builds for a program of Guizo.

A crate with `built-by = "rustc"` in its `[package.metadata.guizo]` stays in Rust. This reads what its `lib.rs`
offers, and writes:

  - a crate of Guizo with the same name, types and functions, that the rest of the program is compiled with;
  - a library in Rust next to it, that the first one calls, and that calls the real crate.

Numbers, `&str` and slices of numbers go over as they are. A `struct` with a private field stays on its side, and
the program holds it without looking in. All other values go over as bytes: `String`, `Vec`, `Option`, `Result`,
tuples, arrays, maps, paths, and every `struct` or `enum` whose fields are all public and of such types.
"""
import json
import re

INTEGERS = {"u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize"}
NUMBERS = INTEGERS | {"f32", "f64"}
SCALARS = NUMBERS | {"bool"}
# What the wire takes besides those: {the name: (how many types it has, where it is)}.
VALUES = {"String": (0, ""), "char": (0, ""), "u128": (0, ""), "i128": (0, ""), "Vec": (1, ""), "Option": (1, ""),
          "Box": (1, ""), "Result": (2, ""), "BTreeMap": (2, "std::collections::"), "PathBuf": (0, "std::path::"),
          "Duration": (0, "std::time::")}
DERIVES = ("Clone", "Copy", "Debug", "Default", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd")
WIRE = '''//! Values as bytes. Both sides have this file, so what one writes the other reads.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::time::Duration;

pub trait Wire: Sized {
    fn put(&self, to: &mut Vec<u8>);
    fn take(from: &mut &[u8]) -> Self;

    fn put_all(values: &[Self], to: &mut Vec<u8>) {
        for value in values {
            value.put(to);
        }
    }

    fn take_all(from: &mut &[u8], count: usize) -> Vec<Self> {
        (0..count).map(|_| Self::take(from)).collect()
    }
}

pub fn to_bytes<T: Wire>(value: &T) -> Vec<u8> {
    let mut to = Vec::new();
    value.put(&mut to);
    to
}

pub fn slice_to_bytes<T: Wire>(values: &[T]) -> Vec<u8> {
    let mut to = Vec::new();
    values.len().put(&mut to);
    T::put_all(values, &mut to);
    to
}

pub fn from_bytes<T: Wire>(mut from: &[u8]) -> T {
    T::take(&mut from)
}

fn first<'a>(from: &mut &'a [u8], count: usize) -> &'a [u8] {
    let whole: &'a [u8] = *from;
    let (first, rest) = whole.split_at(count);
    *from = rest;
    first
}

impl Wire for u8 {
    fn put(&self, to: &mut Vec<u8>) {
        to.push(*self);
    }

    fn take(from: &mut &[u8]) -> Self {
        first(from, 1)[0]
    }

    fn put_all(values: &[Self], to: &mut Vec<u8>) {
        to.extend_from_slice(values);
    }

    fn take_all(from: &mut &[u8], count: usize) -> Vec<Self> {
        first(from, count).to_vec()
    }
}

macro_rules! integers {
    ($($name:ident $size:literal)*) => {$(
        impl Wire for $name {
            fn put(&self, to: &mut Vec<u8>) {
                to.extend_from_slice(&self.to_le_bytes());
            }

            fn take(from: &mut &[u8]) -> Self {
                let mut bytes = [0u8; $size];
                bytes.copy_from_slice(first(from, $size));
                <$name>::from_le_bytes(bytes)
            }
        }
    )*};
}

integers!(u16 2 u32 4 u64 8 u128 16 i8 1 i16 2 i32 4 i64 8 i128 16);

macro_rules! by_another {
    ($($name:ty, $value:ident => $there:expr, $back:expr;)*) => {$(
        impl Wire for $name {
            fn put(&self, to: &mut Vec<u8>) {
                let $value = *self;
                $there.put(to);
            }

            fn take(from: &mut &[u8]) -> Self {
                let $value = Wire::take(from);
                $back
            }
        }
    )*};
}

by_another! {
    usize, value => (value as u64), { let value: u64 = value; value as usize };
    isize, value => (value as i64), { let value: i64 = value; value as isize };
    f32, value => value.to_bits(), f32::from_bits(value);
    f64, value => value.to_bits(), f64::from_bits(value);
    bool, value => (value as u8), { let value: u8 = value; value != 0 };
    char, value => (value as u32), { let value: u32 = value; char::from_u32(value).unwrap() };
}

impl Wire for () {
    fn put(&self, _to: &mut Vec<u8>) {}

    fn take(_from: &mut &[u8]) -> Self {}
}

impl Wire for String {
    fn put(&self, to: &mut Vec<u8>) {
        self.len().put(to);
        to.extend_from_slice(self.as_bytes());
    }

    fn take(from: &mut &[u8]) -> Self {
        let count = usize::take(from);
        String::from_utf8(first(from, count).to_vec()).unwrap()
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn put(&self, to: &mut Vec<u8>) {
        self.len().put(to);
        T::put_all(self, to);
    }

    fn take(from: &mut &[u8]) -> Self {
        let count = usize::take(from);
        T::take_all(from, count)
    }
}

impl Wire for Duration {
    fn put(&self, to: &mut Vec<u8>) {
        (self.as_secs(), self.subsec_nanos()).put(to);
    }

    fn take(from: &mut &[u8]) -> Self {
        let (whole, rest) = Wire::take(from);
        Duration::new(whole, rest)
    }
}

impl Wire for PathBuf {
    fn put(&self, to: &mut Vec<u8>) {
        self.as_os_str().as_bytes().to_vec().put(to);
    }

    fn take(from: &mut &[u8]) -> Self {
        PathBuf::from(OsString::from_vec(Wire::take(from)))
    }
}

impl<K: Wire + Ord, V: Wire> Wire for BTreeMap<K, V> {
    fn put(&self, to: &mut Vec<u8>) {
        self.len().put(to);
        for (key, value) in self {
            key.put(to);
            value.put(to);
        }
    }

    fn take(from: &mut &[u8]) -> Self {
        <Vec<(K, V)>>::take(from).into_iter().collect()
    }
}

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn put(&self, to: &mut Vec<u8>) {
        for value in self {
            value.put(to);
        }
    }

    fn take(from: &mut &[u8]) -> Self {
        std::array::from_fn(|_| T::take(from))
    }
}

impl<T: Wire> Wire for Box<T> {
    fn put(&self, to: &mut Vec<u8>) {
        T::put(self, to);
    }

    fn take(from: &mut &[u8]) -> Self {
        Box::new(T::take(from))
    }
}

impl<T: Wire> Wire for Option<T> {
    fn put(&self, to: &mut Vec<u8>) {
        self.is_some().put(to);
        if let Some(value) = self {
            value.put(to);
        }
    }

    fn take(from: &mut &[u8]) -> Self {
        if bool::take(from) { Some(T::take(from)) } else { None }
    }
}

impl<T: Wire, E: Wire> Wire for Result<T, E> {
    fn put(&self, to: &mut Vec<u8>) {
        self.is_ok().put(to);
        match self {
            Ok(value) => value.put(to),
            Err(why) => why.put(to),
        }
    }

    fn take(from: &mut &[u8]) -> Self {
        if bool::take(from) { Ok(T::take(from)) } else { Err(E::take(from)) }
    }
}

macro_rules! tuples {
    ($(($($name:ident $at:tt)+))*) => {$(
        impl<$($name: Wire),+> Wire for ($($name,)+) {
            fn put(&self, to: &mut Vec<u8>) {
                $(self.$at.put(to);)+
            }

            fn take(from: &mut &[u8]) -> Self {
                ($($name::take(from),)+)
            }
        }
    )*};
}

tuples!((A 0) (A 0 B 1) (A 0 B 1 C 2) (A 0 B 1 C 2 D 3) (A 0 B 1 C 2 D 3 E 4) (A 0 B 1 C 2 D 3 E 4 F 5));
'''


class Refused(Exception):
    """What a crate offers that can't go over."""


# Reading

def blank(text):
    """The text with spaces in the place of comments and of what is in quotes, and with the same length."""
    out, i = list(text), 0

    def clear(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < len(text):
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            clear(i, end)
        elif text.startswith("/*", i):
            depth, end = 1, i + 2
            while depth and end < len(text):
                step = {"/*": 1, "*/": -1}.get(text[end:end + 2], 0)
                depth, end = depth + step, end + (2 if step else 1)
            clear(i, end)
        elif (raw := re.compile(r'\b[bc]?r(#*)"').match(text, i)):
            end = text.find('"' + raw[1], raw.end())
            clear(raw.end(), end)
            end += 1 + len(raw[1])
        elif text[i] == '"':
            end = i + 1
            while text[end] != '"':
                end += 2 if text[end] == "\\" else 1
            end += 1
            clear(i + 1, end - 1)
        elif (letter := re.compile(r"'(\\.[^']*|[^\\'])'").match(text, i)):
            end = letter.end()
            clear(i + 1, end - 1)
        else:
            i += 1
            continue
        i = end
    return "".join(out)


def group_end(text, start):
    """The place after the bracket that closes the one at `start`."""
    depth = 0
    for i in range(start, len(text)):
        depth += (text[i] in "([{") - (text[i] in ")]}")
        if depth == 0:
            return i + 1
    raise Refused("a bracket that doesn't close")


def items(text, code, start, end):
    """[(attributes and comments, header, body or None, whether it is public)] of what is between two places.
    `code` is `text` without comments. A header is the code up to the body or the `;`."""
    found, i = [], start
    while True:
        first = i
        while True:
            while i < end and code[i].isspace():
                i += 1
            if i >= end or code[i] != "#":
                break
            i = group_end(code, code.index("[", i))
        if i >= end:
            return found
        begin, plain = i, re.compile(r"(pub(\s*\([^)]*\))?\s+)?(const\s+(?!(unsafe\s+|async\s+)*fn)|static|use|type)\b")
        needs_semicolon = plain.match(code, i) is not None
        body = None
        while i < end and code[i] != ";":
            if code[i] == "{" and not needs_semicolon:
                body = (i + 1, group_end(code, i) - 1)
                i = body[1]
                break
            i = group_end(code, i) if code[i] in "([{" else i + 1
        header = " ".join(code[begin:body[0] - 1 if body else i].split())
        i += 1
        found.append((text[first:begin].strip(), header, body, re.match(r"pub\s", header + " ") is not None))


def pieces(code, separator=","):
    """A list split at the separators that are in no bracket."""
    out, depth, last = [], 0, 0
    for i, c in enumerate(code):
        depth += (c in "([{<") - (c in ")]}" or (c == ">" and code[i - 1:i] not in ("-", "=")))
        if c == separator and depth == 0:
            out.append(code[last:i])
            last = i + 1
    return [p.strip() for p in out + [code[last:]] if p.strip()]


def read_type(text, own=None):
    """A type as a tuple: ("ref", is it mut, T), ("slice", T), ("array", T, n), ("tuple", ...), or
    (the last name of a path, the types that it takes...)."""
    text = re.sub(r"'\w+\s*", "", text.strip()) if text.strip().startswith("&") else text.strip()
    if text.startswith("&"):
        rest = text[1:].strip()
        is_mut = re.match(r"mut\b", rest) is not None
        return "ref", is_mut, read_type(rest[3:] if is_mut else rest, own)
    if text.startswith("["):
        inner = pieces(text[1:-1], ";")
        return ("array", read_type(inner[0], own), inner[1]) if len(inner) == 2 else ("slice", read_type(inner[0], own))
    if text.startswith("("):
        return ("tuple",) + tuple(read_type(t, own) for t in pieces(text[1:-1]))
    path = re.fullmatch(r"(?:::)?(?:\w+\s*::\s*)*(\w+)\s*(?:<(.*)>)?", text, re.S)
    if path is None or path[1] in ("dyn", "impl", "fn"):
        raise Refused("the type `%s`" % text)
    return (own if path[1] == "Self" and own else path[1],) + tuple(read_type(t, own) for t in pieces(path[2] or ""))


def written(kind):
    """The type as Rust has it."""
    if kind[0] == "ref":
        return "&" + ("mut " if kind[1] else "") + written(kind[2])
    if kind[0] == "slice":
        return "[%s]" % written(kind[1])
    if kind[0] == "array":
        return "[%s; %s]" % (written(kind[1]), kind[2])
    if kind[0] == "tuple":
        return "(%s)" % "".join(written(k) + ", " for k in kind[1:]).strip()
    return kind[0] + ("<%s>" % ", ".join(map(written, kind[1:])) if kind[1:] else "")


def derives_of(attributes):
    return {name.strip().split("::")[-1] for found in re.findall(r"derive\(([^)]*)\)", attributes)
            for name in found.split(",")}


def told(attributes):
    """The documentation of an item, which the copy keeps."""
    return "".join(line.strip() + "\n" for line in attributes.splitlines() if re.match(r"\s*//[/!]", line))


class Interface:
    """What a crate offers: its types, constants and functions."""

    def __init__(self, text):
        self.text, self.code = text, blank(text)
        self.opaque, self.plain, self.constants, self.functions, self.refused = {}, {}, [], [], []
        self.uses = set()  # the names of the library that the copies need
        listed = items(self.text, self.code, 0, len(self.code))
        for attributes, header, body, public in listed:
            if public and re.match(r"pub (struct|enum|union)\b", header):
                self.read(header, lambda: self.add_type(attributes, header, body))
        self.settle()
        for attributes, header, body, public in listed:
            owner = re.fullmatch(r"impl (\w+)", header)
            if owner and owner[1] in {**self.opaque, **self.plain}:
                for item in items(self.text, self.code, *body):
                    if item[3]:
                        self.read(item[1], lambda: self.add_function(item[0], item[1], owner[1]))
            elif public and re.match(r"pub (const (?!(unsafe |async )*fn)|static)", header):
                self.read(header, lambda: self.add_constant(attributes, header))
            elif public and " fn " in header.split("(")[0]:
                self.read(header, lambda: self.add_function(attributes, header, None))
            elif public and re.match(r"pub (mod|use|type|trait|macro)\b", header):
                self.refused.append("`%s`: only the types, constants and functions of `lib.rs` itself go over" % header)

    def read(self, header, action):
        try:
            action()
        except Refused as why:
            self.refused.append("`%s`: %s can't go over" % (header, why))

    def add_type(self, attributes, header, body):
        kind, name, rest = re.fullmatch(r"pub (\w+) (\w+)(.*)", header).groups()
        inside = self.code[body[0]:body[1]] if body else ""
        if kind == "union" or rest.startswith("<"):
            raise Refused("a union, or a type with parameters,")
        fields = None
        if kind == "enum":
            fields = [self.variant(v) for v in pieces(inside)]
        elif body:
            fields = self.fields(inside, "{")
        elif rest.startswith("("):
            fields = self.fields(rest[1:-1], "(")
        one = {"attributes": attributes, "header": header, "kind": kind, "fields": fields}
        (self.opaque if fields is None else self.plain)[name] = one

    def fields(self, code, bracket, public=True):
        """[(name or place, type)], or None if one is private."""
        found = []
        for at, piece in enumerate(pieces(code)):
            piece = re.sub(r"^(#\s*\[[^\]]*\]\s*)+", "", piece)
            if public and not re.match(r"pub\s", piece):
                return None
            piece = re.sub(r"^pub\s+", "", piece)
            name, piece = piece.split(":", 1) if bracket == "{" else (str(at), piece)
            found.append((name.strip(), piece.strip()))
        return bracket, found

    def variant(self, code):
        """(its name, its fields, what comes after them, what comes before them)."""
        first = "#[default]\n    " if re.match(r"(#\s*\[[^\]]*\]\s*)*#\s*\[\s*default\s*\]", code) else ""
        code = re.sub(r"^(#\s*\[[^\]]*\]\s*)+", "", code)
        name, rest = re.match(r"(\w+)\s*(.*)", code, re.S).groups()
        if rest[:1] in ("(", "{"):
            return name, self.fields(rest[1:rest.rindex({"(": ")", "{": "}"}[rest[0]])], rest[0], public=False), "", first
        return name, ("", []), " " + " ".join(rest.split()) if rest else "", first

    def settle(self):
        """A type with public fields that can't go over as bytes stays on its side, if it is a struct."""
        changed = True
        while changed:
            changed = False
            for name, one in list(self.plain.items()):
                groups = [v[1] for v in one["fields"]] if one["kind"] == "enum" else [one["fields"]]
                try:
                    for _, fields in groups:
                        for _, kind in fields:
                            self.data(read_type(kind, name))
                except Refused as why:
                    del self.plain[name]
                    changed = True
                    if one["kind"] == "enum":
                        self.refused.append("`%s`: %s can't go over" % (one["header"], why))
                    else:
                        self.opaque[name] = dict(one, fields=None)

    def data(self, kind):
        """The type again, if its values go over as bytes."""
        head, inner = kind[0], kind[1:]
        if head == "array":
            self.data(kind[1])
        elif (head in SCALARS | set(self.plain) and not inner or head == "tuple" and len(inner) <= 6
              or head not in self.opaque and VALUES.get(head, (None, ""))[0] == len(inner)):
            self.uses |= {VALUES[head][1] + head} if VALUES.get(head, (0, ""))[1] else set()
            for one in inner:
                self.data(one)
        else:
            raise Refused("the type `%s`" % written(kind))
        return kind

    def add_constant(self, attributes, header):
        found = re.fullmatch(r"pub const (\w+) ?: ?(.+?) ?= ?(.+)", header)
        if found is None or read_type(found[2])[0] not in SCALARS or not re.fullmatch(r"[\w\s.+*/()<|-]+", found[3]):
            raise Refused("a static, or a constant that isn't a plain number,")
        self.constants.append(told(attributes) + header + ";\n")

    def add_function(self, attributes, header, owner):
        found = re.match(r"pub ((?:const |async |unsafe |extern )*)fn (\w+) ?(<)?", header)
        if re.search(r"#\s*\[\s*cfg", attributes):
            raise Refused("a function with a `cfg`")
        if found is None or found[3] or " where " in header or re.search("async|unsafe|extern", found[1]):
            raise Refused("a function that is generic, `async`, `unsafe` or `extern`")
        start = header.index("(")
        end = group_end(header, start)
        takes, gives = [], header[end:].strip()
        for at, piece in enumerate(pieces(header[start + 1:end - 1])):
            this = re.fullmatch(r"(& ?)?('\w+ )?(mut )?self(?: ?: ?(.*))?", piece)
            if this:
                kind = read_type(this[4], owner) if this[4] else (owner,)
                takes.append(("self", ("ref", bool(this[3]), kind) if this[1] else kind))
            else:
                name, kind = piece.split(":", 1)
                name = re.sub(r"^mut\s+", "", name.strip())
                takes.append((name if re.fullmatch(r"[a-z]\w*", name) else "a%d" % at, read_type(kind, owner)))
        gives = None if not gives else ("!",) if gives[2:].strip() == "!" else read_type(gives[2:], owner)
        one = {"name": found[2], "owner": owner, "takes": takes, "gives": gives, "attributes": attributes}
        for _, kind in takes:
            self.crossing(kind)
        self.answer(gives)
        self.functions.append(one)

    def crossing(self, kind):
        """How a parameter goes over: (its type between the two, from the program to that, from that to the crate)."""
        head = kind[0]
        if head in SCALARS and len(kind) == 1:
            return head, "%s", "%s"
        if head in self.opaque:
            return "Raw" + head, "%s.0", "%s"
        if head == "ref":
            is_mut, to = kind[1], kind[2]
            if to == ("str",) and not is_mut or to[0] == "slice" and to[1][0] in NUMBERS:
                return written(kind), "%s", "%s"
            if to[0] in self.opaque:
                return "&" + ("mut " if is_mut else "") + "Raw" + to[0], "&%s%%s.0" % ("mut " if is_mut else ""), "%s"
            if is_mut:
                raise Refused("a `&mut` to a value that goes over as bytes")
            if to == ("Path",):
                self.uses |= {"std::path::Path"}
                return "&[u8]", "&wire::to_bytes(&%s.to_path_buf())", "&wire::from_bytes::<std::path::PathBuf>(%s)"
            if to[0] == "slice":
                self.data(to[1])
                return "&[u8]", "&wire::slice_to_bytes(%s)", "&wire::from_bytes::<Vec<%s>>(%%s)" % written(to[1])
            self.data(to)
            return "&[u8]", "&wire::to_bytes(%s)", "&wire::from_bytes::<%s>(%%s)" % written(to)
        if kind == ("Option", ("ref", False, ("str",))):
            return "&[u8]", "&wire::to_bytes(&%s.map(String::from))", "wire::from_bytes::<Option<String>>(%s).as_deref()"
        self.data(kind)
        return "&[u8]", "&wire::to_bytes(&%s)", "wire::from_bytes::<%s>(%%s)" % written(kind)

    def answer(self, kind):
        """How a result comes back: (its type between the two, from the crate to that, from that to the program)."""
        if kind is None or kind == ("tuple",):
            return None, "%s", "%s"
        if kind[0] == "!" or kind[0] in SCALARS:
            return kind[0], "%s", "%s"
        if kind[0] in self.opaque:
            return "Raw" + kind[0], "%s", kind[0] + "(%s)"
        if kind[0] in ("Option", "Result") and len(kind) > 1 and kind[1][0] in self.opaque:
            name, bad = kind[1][0], ""
            if kind[0] == "Result" and len(kind) == 3:
                self.data(kind[2])
                bad = "wire::from_bytes(&taken(raw::rest_of_%s(&maybe)))" % name
            elif kind[0] == "Result":
                raise Refused("the type `%s`" % written(kind))
            good, none = ("Ok", "Err(%s)" % bad) if bad else ("Some", "None")
            there = ("match %%s {\n        %s(value) => Maybe%s { value: Some(value), rest: Vec::new() },\n        %s => "
                     "Maybe%s { value: None, rest: %s },\n    }") % (
                         good, name, "Err(why)" if bad else "None", name, "wire::to_bytes(&why)" if bad else "Vec::new()")
            back = ("{\n        let mut maybe = %%s;\n        if raw::is_%s(&maybe) { %s(%s(raw::take_%s(&mut maybe))) } "
                    "else { %s }\n    }") % (name, good, name, name, none)
            return "Maybe" + name, there, back
        self.data(kind)
        return "Bytes", "Bytes(wire::to_bytes(&%s))", "wire::from_bytes(&taken(%s))"


# Writing

def wire_of(one, path):
    """`impl Wire` for a type with public fields. `path` is what leads to the type."""
    def group(fields):
        bracket, listed = fields
        names = [(n, "v%s" % n if bracket == "(" else n) for n, _ in listed]
        if not bracket:
            return "", ""
        pattern = ", ".join(v if bracket == "(" else n for n, v in names)
        value = ", ".join("Wire::take(from)" if bracket == "(" else "%s: Wire::take(from)" % n for n, _ in names)
        close = {"(": ")", "{": " }"}[bracket]
        return " " * (bracket == "{") + bracket + " " * (bracket == "{") + pattern + close, \
            " " * (bracket == "{") + bracket + " " * (bracket == "{") + value + close

    def puts(fields):
        return "".join("%s.put(to); " % ("v" + n if fields[0] == "(" else n) for n, _ in fields[1])

    if one["kind"] == "struct":
        fields = one["fields"] or ("", [])
        pattern, value = group(fields)
        put = "        let %s%s = self;\n        %s\n" % (path, pattern, puts(fields).strip())
        take = "        %s%s\n" % (path, value)
    else:
        put, take = "        match self {\n", "        match u32::take(from) {\n"
        for at, (variant, fields, _, _) in enumerate(one["fields"]):
            pattern, value = group(fields)
            put += "            %s::%s%s => { %du32.put(to); %s}\n" % (path, variant, pattern, at, puts(fields))
            take += "            %du32 => %s::%s%s,\n" % (at, path, variant, value)
        put += "        }\n"
        take += "            other => panic!(\"no variant {other}\"),\n        }\n"
    return ("impl Wire for %s {\n    #[allow(unused_variables)]\n    fn put(&self, to: &mut Vec<u8>) {\n%s    }\n\n"
            "    #[allow(unused_variables)]\n    fn take(from: &mut &[u8]) -> Self {\n%s    }\n}\n\n" % (path, put, take))


def declared(name, one):
    """A type with public fields, as the program sees it."""
    derives = [d for d in DERIVES if d in derives_of(one["attributes"])]
    text = told(one["attributes"]) + ("#[derive(%s)]\n" % ", ".join(derives) if derives else "")
    if one["kind"] == "enum":
        lines = ["    %s%s%s%s,\n" % (first, variant, " {" + ", ".join("%s: %s" % f for f in fields[1]) + "}" if fields[0] == "{"
                                    else "(" + ", ".join(k for _, k in fields[1]) + ")" if fields[0] else "", value)
                 for variant, fields, value, first in one["fields"]]
        return text + "pub enum %s {\n%s}\n\n" % (name, "".join(lines))
    bracket, fields = one["fields"]
    if bracket == "(":
        return text + "pub struct %s(%s);\n\n" % (name, ", ".join("pub " + kind for _, kind in fields))
    return text + "pub struct %s {\n%s}\n\n" % (name, "".join("    pub %s: %s,\n" % field for field in fields))


def halves(crate, side, text, markers):
    """(the crate of Guizo, the library in Rust, what was left out), for the crate `crate` whose `lib.rs` has `text`.
    `markers` says which types are `Send` or `Sync`, by name."""
    faces = Interface(text)
    imports, rust, front = [], [], []
    for name, one in faces.opaque.items():
        marks = "".join(" + " + mark for mark in ("Send", "Sync") if name in markers.get(mark.lower(), []))
        imports.append("pub type Raw%s: Drop%s;" % (name, marks))
        rust.append("pub type Raw%s = %s::%s;\n" % (name, crate, name))
        front.append(told(one["attributes"]) + "pub struct %s(raw::Raw%s);\n\n" % (name, name))
        derives = derives_of(one["attributes"])
        if "Debug" in derives:
            front.append("impl std::fmt::Debug for %s {\n    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> "
                         "std::fmt::Result {\n        to.write_str(\"%s(..)\")\n    }\n}\n\n" % (name, name))
        for trait, function, takes, gives in (("Clone", "clone", "&self", "&self.0"), ("Default", "default", "", "")):
            if trait in derives:
                raw = "this: &Raw%s" % name if takes else ""
                imports.append("pub safe fn %s_%s(%s) -> Raw%s;" % (function, name, raw, name))
                rust.append("pub fn %s_%s(%s) -> Raw%s {\n    %s\n}\n" % (
                    function, name, raw, name, "this.clone()" if takes else "Default::default()"))
                front.append("impl %s for %s {\n    fn %s(%s) -> Self {\n        %s(raw::%s_%s(%s))\n    }\n}\n\n" % (
                    trait, name, function, takes, name, function, name, gives))
    front += [declared(name, one) for name, one in faces.plain.items()]
    front += faces.constants + (["\n"] if faces.constants else [])
    methods, maybes = {}, set()
    for one in faces.functions:
        owner = one["owner"]
        name = "%s_%s" % (owner or "fn", one["name"])
        between, there, takes, gives = [], [], [], []
        for argument, kind in one["takes"]:
            middle, outgoing, incoming = faces.crossing(kind)
            inner = "this" if argument == "self" else argument
            between.append("%s: %s" % (inner, middle))
            gives.append(outgoing % argument)
            there.append(incoming % inner)
            if argument == "self":
                takes.append("&mut self" if kind[:2] == ("ref", True) else "&self" if kind[0] == "ref" else "self")
            else:
                takes.append("%s: %s" % (argument, written(kind)))
        middle, out, back = faces.answer(one["gives"])
        maybes |= {middle[5:]} if middle and middle.startswith("Maybe") else set()
        arrow = " -> " + middle if middle else ""
        imports.append("pub safe fn %s(%s)%s;" % (name, ", ".join(between), arrow))
        real = "%s::%s%s" % (crate, owner + "::" if owner else "", one["name"])
        rust.append("pub fn %s(%s)%s {\n    %s\n}\n" % (name, ", ".join(between), arrow,
                                                        out % ("%s(%s)" % (real, ", ".join(there)))))
        shown = "" if one["gives"] is None else " -> " + ("!" if one["gives"][0] == "!" else written(one["gives"]))
        methods.setdefault(owner, []).append("%spub fn %s(%s)%s {\n    %s\n}\n" % (
            told(one["attributes"]), one["name"], ", ".join(takes), shown,
            back % ("raw::%s(%s)" % (name, ", ".join(gives)))))
    for name in sorted(maybes):
        imports.append("pub type Maybe%s: Drop;" % name)
        rust.append("pub struct Maybe%s {\n    value: Option<Raw%s>,\n    rest: Vec<u8>,\n}\n" % (name, name))
        for function, takes, gives, does in (("is", "&", "bool", "maybe.value.is_some()"),
                                             ("take", "&mut ", "Raw" + name, "maybe.value.take().unwrap()"),
                                             ("rest_of", "&", "Bytes", "Bytes(maybe.rest.clone())")):
            head = "fn %s_%s(maybe: %sMaybe%s) -> %s" % (function, name, takes, name, gives)
            imports.append("pub safe %s;" % head)
            rust.append("pub %s {\n    %s\n}\n" % (head, does))
    imports += ["pub type Bytes: Drop;", "pub safe fn count(bytes: &Bytes) -> usize;",
                "pub safe fn copy(bytes: &Bytes, to: &mut [u8]);"]
    rust.append("pub struct Bytes(Vec<u8>);\n\npub fn count(bytes: &Bytes) -> usize {\n    bytes.0.len()\n}\n\n"
                "pub fn copy(bytes: &Bytes, to: &mut [u8]) {\n    to.copy_from_slice(&bytes.0);\n}\n")

    def shifted(lines):
        return "".join("    " + line if line.strip() else line for line in "\n".join(lines).splitlines(True))

    note = "// Written by from-cargo, from what the crate `%s` offers. `rustc` builds that crate.\n" % crate
    uses = "".join("use %s;\n" % name for name in sorted(faces.uses))
    program = (note + "#![allow(dead_code, non_snake_case)]\n\nmod wire;\n%suse wire::Wire;\n\nmod raw {\n"
               '    #[rust_path = "%s"]\n    unsafe extern "Rust" {\n%s    }\n}\n\n'
               "fn taken(bytes: raw::Bytes) -> Vec<u8> {\n    let mut to = vec![0u8; raw::count(&bytes)];\n"
               "    raw::copy(&bytes, &mut to);\n    to\n}\n\n" % (
                   uses, side, "".join("        %s\n" % line for line in imports)))
    program += "".join(front) + "".join(wire_of(one, name) for name, one in faces.plain.items())
    program += "".join("impl %s {\n%s}\n\n" % (owner, shifted(found)) if owner else "\n".join(found) + "\n"
                       for owner, found in methods.items())
    library = (note + "#![allow(dead_code, non_snake_case, unused_imports, clippy::all)]\n\nmod wire;\n"
               "%suse wire::Wire;\nuse %s::*;\n\n" % (uses, crate) + "\n".join(rust) + "\n"
               + "".join(wire_of(one, "%s::%s" % (crate, name)) for name, one in faces.plain.items()))
    return program.rstrip() + "\n", library.rstrip() + "\n", faces.refused


def write_halves(to, name, package, target, features, lock, markers):
    """Writes both to `to/crates/name`. Returns the entry of the manifest, and what was left out."""
    folder, side = to / "crates" / name, name + "_side"
    crate = target["name"].replace("-", "_")
    with open(target["src_path"], encoding="utf-8") as file:
        program, library, left_out = halves(crate, side, file.read(), markers)
    (folder / "src").mkdir(parents=True)
    (folder / "rust/src").mkdir(parents=True)
    manifest = ('[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[dependencies.%s]\n'
                'package = %s\npath = %s\ndefault-features = false\nfeatures = %s\n' % (
                    side, crate, json.dumps(package["name"]), json.dumps(str(package["folder"])),
                    json.dumps(sorted(features))))
    for file, text in (("src/lib.rs", program), ("src/wire.rs", WIRE), ("rust/src/lib.rs", library),
                       ("rust/src/wire.rs", WIRE), ("rust/Cargo.toml", manifest)):
        (folder / file).write_text(text, encoding="utf-8", newline="")
    if lock.is_file():
        (folder / "rust/Cargo.lock").write_bytes(lock.read_bytes())
    return {"path": "crates/" + name, "edition": "2024", "rust": "crates/%s/rust" % name, "tests": False,
            "deps": ["alloc", "std"]}, left_out
