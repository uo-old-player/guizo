"""Tests of the search for tables that are wider than the page."""

import unittest

from guizo_tools import tables

PATH = "`" + "rattle/" * 12 + "main.rt`"  # 91 characters without a place to break


def page(*rows: str, heading: str = "| What | Where | Why |") -> str:
    return "\n".join(["# Page", "", heading, "|---|---|---|", *rows, ""])


class TooWide(unittest.TestCase):
    def found(self, text: str) -> list[str]:
        return tables.too_wide("docs/A.md", text)

    def test_a_table_that_fits(self) -> None:
        self.assertEqual(self.found(page("| a | `b` | " + "many short words " * 40 + "|")), [])

    def test_the_line_of_a_table_that_does_not_fit(self) -> None:
        found = self.found(page("| a | b | c |", f"| a | {PATH} | {PATH[:40]}` |"))
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].startswith("docs/A.md:3: this table needs about "), found[0])

    def test_columns_add_up(self) -> None:
        half = "`" + "x" * 55 + "`"
        self.assertEqual(self.found(page(f"| {half} | b | c |", f"| a | b | {half} |"))[0][:12], "docs/A.md:3:")
        self.assertEqual(self.found(page(f"| {half} | b | c |", f"| {half} | b | c |")), [])

    def test_only_the_words_of_a_link_count(self) -> None:
        self.assertEqual(self.found(page(f"| a | [b](https://example.org/{'x' * 200}) | c |")), [])
        self.assertEqual(len(self.found(page(f"| a | [`{'x' * 120}`](b.md) | c |"))), 1)

    def test_a_hyphen_is_a_place_to_break(self) -> None:
        self.assertEqual(self.found(page(f"| a | `{'word-' * 40}` | c |")), [])
        self.assertEqual(len(self.found(page(f"| a | `{'word_' * 40}` | c |"))), 1)

    def test_a_bar_in_a_cell(self) -> None:
        self.assertEqual(tables.cells(r"| a \| b | c |"), ["a | b", "c"])
        self.assertEqual(tables.cells(r"a | b \|"), ["a", "b |"])

    def test_a_table_in_a_block_of_code_is_not_a_table(self) -> None:
        self.assertEqual(self.found("```\n" + page(f"| {PATH} | {PATH} | c |") + "```\n"), [])

    def test_each_table_of_a_page(self) -> None:
        wide = page(f"| {PATH} | {PATH} | c |")
        self.assertEqual([it.split(":")[1] for it in self.found(wide + "\n" + page("| a | b | c |") + "\n" + wide)], ["3", "15"])


if __name__ == "__main__":
    unittest.main()
