#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Prints the tables of a run of run.sh, in Markdown.

usage: results.py RESULTS.json [--check] [--page README.md RUN_URL] [--record NEW.json]

With --check it fails when Guizo builds a faulty program with a proof, or refuses the correct one beside it. It
does not fail on a time: a time is what it is, and the page shows the ones that Guizo loses too. --page puts the tables
between the two marks of the page, and --record writes the results without each single round.
"""

import json
import sys
from pathlib import Path

SPEED = {
    "nbody": "Planets that pull each other (`f64`)",
    "spectral": "The norm of a matrix (`f64`)",
    "fannkuch": "Turning permutations over",
    "matmul": "Multiplying two matrices",
    "sort": "Sorting 5 million numbers",
    "words": "Counting words in a map",
    "words_secure": "The same, with a map that a stranger cannot slow down",
    "json": "Reading and writing a tree of JSON",
}
SAFETY = {
    "01_use_after_free": "Memory used after it was given back",
    "02_view_outlives_owner": "A view that outlives what it looks at",
    "03_view_while_growing": "A view kept while the list grows",
    "04_data_race": "Two threads that write one number",
    "05_index_past_the_end": "An index past the end",
    "06_overflow": "A sum that does not fit",
    "07_division_by_zero": "A division by zero",
    "08_sort_loses_a_number": "A sort that loses a number, against its promise",
    "09_split_loses_a_cent": "A bill split that loses a cent, against its promise",
}


def seconds(entry, tool):
    return entry["median"][tool]["cpu"]


def times(result):
    """How each program did: the processor time in the middle of the rounds, in seconds."""
    speed = result["speed"]
    lines = [
        "| Program | Rust | Blood | Guizo | Guizo beside Blood |",
        "|---|--:|--:|--:|---|",
    ]
    for name, entry in speed["programs"].items():
        rust, blood, guizo = (seconds(entry, tool) for tool in ("rust", "blood", "guizo"))
        lines.append(f"| {SPEED[name]} | {rust:.2f} | {blood:.2f} | {guizo:.2f} | {beside(blood, guizo)} |")
    return "\n".join(lines)


def beside(blood, guizo):
    # On a shared machine, the rounds of one program differ by some parts in a hundred, so that much says nothing.
    if guizo * 1.1 < blood:
        return f"**{blood / guizo:.1f} times as fast**"
    if blood * 1.1 < guizo:
        return f"{guizo / blood:.1f} times as slow"
    return "about the same"


def builds(result):
    compiled = result["compile"]
    lines = ["| What is timed | Rust | Blood | Guizo |", "|---|--:|--:|--:|"]
    names = {
        "large build from-nothing": "A build to give to others, from nothing",
        "large build after-one-line": "The same, after a change of one line",
        "large build-dev from-nothing": "A build to try something, from nothing",
        "large build-dev after-one-line": "The same, after a change of one line",
        "large check from-nothing": "Every check of the language, and for Guizo every proof, from nothing",
        "large check after-one-line": "The same, after a change of one line",
    }
    for key, name in names.items():
        row = [compiled["median"][f"{key} {tool}"]["wall"] for tool in ("rust", "blood", "guizo")]
        lines.append(f"| {name} | " + " | ".join(f"{it:.2f} s" for it in row) + " |")
    return "\n".join(lines)


def sizes(result):
    """The smallest and the largest program of each, without its table of names."""
    said = []
    for tool, name in (("guizo", "Guizo"), ("blood", "Blood"), ("rust", "Rust")):
        all_of_them = [entry["stripped"][tool] for entry in result["speed"]["programs"].values()]
        said.append(f"{min(all_of_them) // 1000} to {max(all_of_them) // 1000} KB with {name}")
    return ", ".join(said)


def ended(seen):
    """What became of a faulty program: `refused`, `stopped`, `sometimes` or `ran`."""
    for step, answer in seen.items():
        if step != "runs" and answer["exit"] != 0:
            return "refused"
    failed = [run["exit"] != 0 for run in seen["runs"]]
    if not failed:
        return "refused"
    return "stopped" if all(failed) else "sometimes" if any(failed) else "ran"


WORDS = {
    "refused": "Refused before it runs",
    "stopped": "Built. It stops when it runs",
    "sometimes": "Built. It stops only on the input that shows the fault",
    "ran": "Built. It runs and gives a wrong answer",
}


def safety(result):
    lines = ["| The fault | Rust | Blood | Guizo |", "|---|---|---|---|"]
    for name, kinds in result["safety"].items():
        bad = kinds["bad"]
        row = [WORDS[ended(bad[tool])] if tool in bad else "Not tried" for tool in ("rust", "blood", "guizo")]
        # (in bold only where Guizo alone refuses it: where all three do, nobody is ahead)
        alone = row[2] == WORDS["refused"] and WORDS["refused"] not in row[:2]
        lines.append(f"| {SAFETY[name]} | {row[0]} | {row[1]} | {'**' + row[2] + '**' if alone else row[2]} |")
    return "\n".join(lines)


def faults(result):
    """What would make the page untrue."""
    wrong = []
    for name, kinds in result["safety"].items():
        if ended(kinds["bad"]["guizo"]) != "refused":
            wrong.append(f"{name}: Guizo proved the faulty program")
        good = kinds.get("good", {}).get("guizo")
        if good is None or good["prove"]["exit"] != 0 or not good["runs"] or any(run["exit"] != 0 for run in good["runs"]):
            wrong.append(f"{name}: Guizo did not prove and run the correct program")
    return wrong


def tables(result):
    machine, versions = result["machine"], result["versions"]
    guizo = next(line.split(": ", 1)[1] for line in versions["guizo"] if line.startswith("version"))
    lines = result["compile"]["lines"]["large"]["rust"]
    return f"""Guizo {guizo}, {versions['blood'].split(' (')[0].capitalize()} and Rust {versions['rust'].split()[1]}, on {machine['processor']}, \
{result['speed']['rounds']} rounds.

### The same fault in each language

{safety(result)}

### Seconds of processor time

{times(result)}

### Seconds until a program is built or checked

The program has {lines:,} lines.

{builds(result)}

The eight programs above take {sizes(result)}."""


def on_page(page, result, address):
    start, end = "<!-- results -->\n", "<!-- /results -->"
    before, rest = page.split(start)
    return f"{before}{start}Seen in [run {address.rsplit('/', 1)[1]}]({address}). {tables(result)}\n{end}{rest.split(end)[1]}"


def main():
    words = sys.argv[1:]
    result = json.loads(Path(words[0]).read_text(encoding="utf-8"))
    print(tables(result))
    if "--page" in words:
        page, address = words[words.index("--page") + 1 :][:2]
        Path(page).write_text(on_page(Path(page).read_text(encoding="utf-8"), result, address), encoding="utf-8")
    if "--record" in words:
        for entry in result["speed"]["programs"].values():
            entry.pop("runs", None)
        result["compile"].pop("runs", None)
        text = json.dumps(result, indent=1, ensure_ascii=False) + "\n"
        Path(words[words.index("--record") + 1]).write_text(text, encoding="utf-8")
    wrong = faults(result)
    for line in wrong:
        print(f"error: {line}", file=sys.stderr)
    return 1 if wrong and "--check" in words else 0


if __name__ == "__main__":
    sys.exit(main())
