"""Finds the tables of a Markdown page that are wider than the page.

The forge shows a page in a column of 861 pixels, on a screen of 1,280. It breaks the text of a cell at a space or
behind a hyphen, and nowhere else, so each column is at least as wide as its longest word, and a path in backticks is
one word. A table that needs more gets a scroll bar, and its last columns are off the screen. On 2026-12-27 that was so
for 39 tables of the fork's pages. Such rows are a list: an item for each row, and in it a line for each cell.

The width here is an estimate from the count of characters. It was compared with what a browser measured on 1,038
tables of this repository: with the limit below it finds each of the 94 that were too wide, and four that fitted, all by
less than ten pixels or so.
"""

import re
from collections.abc import Iterator

LIMIT = 850
CODE, TEXT, HEADING = 8.17, 8.0, 8.6  # pixels for each character
CODE_EDGE = 5.5  # on each side of a text in backticks
CELL_EDGES = 27

_RULE = re.compile(r"^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$")
_FENCE = re.compile(r"^\s*(```|~~~)")
_LINK = re.compile(r"!?\[((?:`[^`]*`|[^\]`])*)\]\([^)\s]*(?:\s+\"[^\"]*\")?\)")
_CODE = re.compile(r"(`+[^`]*`+)")
_BREAK = re.compile(r"\s+|(?<=-)(?=[A-Za-z])|(?<=\?)")


def cells(line: str) -> list[str]:
    """The cells of one line of a table."""
    line = line.strip().removeprefix("|")
    if line.endswith("|") and not line.endswith("\\|"):
        line = line[:-1]
    return [cell.strip().replace("\\|", "|") for cell in re.split(r"(?<!\\)\|", line)]


def longest_word(cell: str, letter: float = TEXT) -> float:
    """The width in pixels of the longest part of a cell that no line break can split."""
    widest = word = 0.0
    for part in _CODE.split(_LINK.sub(r"\1", cell)):
        code = part.startswith("`")
        words = _BREAK.split(part.strip("`") if code else re.sub(r"<[^>]*>", " ", part).replace("**", ""))
        word += CODE_EDGE * code
        for number, text in enumerate(words):
            if number:
                widest, word = max(widest, word), 0.0
            word += len(text) * (CODE if code else letter)
        word += CODE_EDGE * code
    return max(widest, word)


def tables(text: str) -> Iterator[tuple[int, list[list[str]]]]:
    """Each table of a page: the line of its heading, and its rows of cells with the heading first."""
    lines = text.splitlines()
    fenced, number = False, 0
    while number < len(lines):
        fenced ^= bool(_FENCE.match(lines[number]))
        heading = number - 1
        number += 1
        if fenced or heading < 0 or "|" not in lines[heading] or "|" not in lines[heading + 1] or not _RULE.match(lines[heading + 1]):
            continue
        while number < len(lines) and lines[number].lstrip().startswith("|"):
            number += 1
        yield heading + 1, [cells(line) for line in [lines[heading], *lines[heading + 2:number]]]


def width(rows: list[list[str]]) -> float:
    """The least width in pixels of a table."""
    heading, *rest = rows
    return sum(CELL_EDGES + max([longest_word(name, HEADING), *(longest_word(row[at]) for row in rest if at < len(row))])
               for at, name in enumerate(heading))


def too_wide(name: str, text: str) -> list[str]:
    """Every table of one page that the forge would cut, with its line."""
    return [f"{name}:{line}: this table needs about {width(rows):.0f} pixels and the page has {LIMIT}: make it a list, with an item for each row"
            for line, rows in tables(text) if width(rows) > LIMIT]
