# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Compares the library `xml` with the parser of Python (expat) on documents drawn from a seed, whole and broken.

Usage: python3 compare.py REWRITE [DOCUMENTS] [SEED], where REWRITE is examples/rewrite.rs, built.

Both have to refuse the same documents. Of the others, what the library wrote has to be the same tree for Python as the
document itself.
"""

import random
import re
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ElementTree
from pathlib import Path

NAMES = ("a", "b", "item", "x-1", "_y", "ção", "日本", "p:a", "q:b", "p:item")
SPACES = ("urn:1", "urn:2", "http://example.com/a?b=1&amp;c=2")
TEXTS = ("x", " ", "\n", "\r\n", "\t", "é", "日", "&lt;", "&amp;", "&gt;", "&quot;", "&apos;", "&#65;", "&#x1F600;", "&#13;", "&#10;", "]]", ">", "1 = 2",
         "<!-- note -->", "<!---->", "<?do it?>", "<?do?>", "<![CDATA[ <a> & ]]>", "<![CDATA[]]>")
# What breaks a document most often, put at a random place.
BREAKS = ("<", ">", "&", ";", "'", '"', "=", "/", "!", "?", "-", "--", "]]>", ":", " ", "\x00", "\x01", "\x7f", "&#0;", "&x;", "<a>", "</a>", "<a/>", "xmlns=''",
          " p:a='1'", " a='1'", "<!--", "-->", "<?xml version='1.0'?>", "\ufffe", "é", "0")

# Python takes any version, where XML has 1.0, 1.1 and so on, and it takes `UTF---8` for UTF-8.
FIRST = rb"(\xef\xbb\xbf)?<\?xml version="
ODD = re.compile(FIRST + rb"(['\"])(?!1\.[0-9]+\2)|" + FIRST + rb"\S+ encoding=(['\"])(?!(UTF-8|ISO-8859-1)\4)")


def attribute(rng: random.Random, name: str) -> str:
    quote = rng.choice("'\"")
    value = "".join(it for it in rng.choices(TEXTS, k=rng.randint(0, 4)) if not it.startswith("<"))
    return f" {name}{rng.choice(('=', ' = '))}{quote}{value}{quote}"


def element(rng: random.Random, depth: int) -> str:
    name = rng.choice(NAMES)
    tag = name
    if depth == 0:
        tag += f" xmlns:p='{rng.choice(SPACES)}' xmlns:q='{rng.choice(SPACES)}'"
    if rng.random() < 0.2:
        tag += f" xmlns='{rng.choice((*SPACES, ''))}'"
    if depth and rng.random() < 0.1:
        tag += f" xmlns:p='{rng.choice(SPACES)}'"
    for one in rng.sample(NAMES, rng.choice((0, 0, 1, 2, 3))):
        tag += attribute(rng, one)
    if rng.random() < 0.2:
        return f"<{tag}/>"
    inside = "".join(element(rng, depth + 1) if depth < 6 and rng.random() < 0.4 else rng.choice(TEXTS) for _ in range(rng.randint(0, 5)))
    return f"<{tag}>{inside}</{name}{rng.choice(('', '', ' '))}>"


def document(rng: random.Random) -> bytes:
    first = rng.choice(("", "<?xml version='1.0'?>", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone='yes' ?>\n", "\ufeff"))
    text = first + rng.choice(("", "<!-- before -->\n")) + element(rng, 0) + rng.choice(("", "\n", "<!-- after -->", "<?after?>"))
    for _ in range(rng.choice((0, 0, 1, 1, 2))):
        at = rng.randint(0, len(text))
        text = text[:at] + rng.choice(BREAKS) + text[at + rng.choice((0, 0, 1, 3)):]
    if rng.random() < 0.15:
        return ("<?xml version='1.0' encoding='ISO-8859-1'?>" + element(rng, 0)).encode("latin-1", "xmlcharrefreplace")
    return text.encode("utf-8")


def python(data: bytes) -> ElementTree.Element | None:
    try:
        return ElementTree.fromstring(data)
    except (ElementTree.ParseError, ValueError, LookupError):
        return None


def tree(it: ElementTree.Element) -> tuple:
    return it.tag, it.attrib, it.text or "", it.tail or "", [tree(child) for child in it]


def main() -> int:
    rewrite = Path(sys.argv[1]).resolve()
    wanted = int(sys.argv[2]) if len(sys.argv) > 2 else 2000
    rng = random.Random(int(sys.argv[3]) if len(sys.argv) > 3 else 1)
    good = compared = 0
    found = []
    for start in range(0, wanted, 500):
        with tempfile.TemporaryDirectory() as folder:
            documents = {f"{start + number}.xml": document(rng) for number in range(min(500, wanted - start))}
            documents = {name: data for name, data in documents.items() if not ODD.match(data)}
            compared += len(documents)
            for name, data in documents.items():
                Path(folder, name).write_bytes(data)
            done = subprocess.run([rewrite, *documents], cwd=folder, capture_output=True)
            if done.returncode not in (0, 1) or done.stderr:
                print(f"the program ended with {done.returncode}: {done.stderr[:500]}")
                return 1
            said = dict(line.split(": ", 1) for line in done.stdout.decode("utf-8").splitlines() if ".xml: " in line)
            for name, data in documents.items():
                theirs, out = python(data), Path(folder, name + ".out")
                good += theirs is not None
                if (theirs is None) != (not out.exists()):
                    found.append(f"{'Python' if theirs is None else 'the library'} refuses {data!r}: {said.get(name, '')}")
                elif theirs is not None and tree(theirs) != tree(ElementTree.fromstring(out.read_bytes())):
                    found.append(f"another tree: {data!r} became {out.read_bytes()!r}")
    print("\n".join(found[:12]))
    print(f"{compared} documents, {good} of them good, {len(found)} differences")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
