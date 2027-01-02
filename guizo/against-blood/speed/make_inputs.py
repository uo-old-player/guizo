#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Writes the two input files, the same ones every time: words.txt and tree.json."""
import json, random, sys
folder = sys.argv[1]
r = random.Random(7)
letters = "abcdefghijklmnopqrstuvwxyz"
vocabulary = ["".join(r.choice(letters) for _ in range(r.randint(3, 12))) for _ in range(200_000)]
total, cumulative = 0.0, []
for i in range(len(vocabulary)):
    total += 1.0 / (i + 1)
    cumulative.append(total)
with open(f"{folder}/words.txt", "w", newline="\n") as f:
    for _ in range(1000):
        f.write("\n".join(" ".join(r.choices(vocabulary, cum_weights=cumulative, k=10)) for _ in range(1000)) + "\n")
def row(i):
    return {
        "id": i, "name": " ".join(r.choice(vocabulary) for _ in range(3)), "active": r.random() < 0.5, "parent": None,
        "scores": [r.randint(-100_000, 100_000) for _ in range(8)],
        "note": 'a "quoted" word\tand a line\n', "place": {"x": r.randint(0, 9999), "y": r.randint(-9999, 0)},
    }
with open(f"{folder}/tree.json", "w", newline="\n") as f:
    json.dump([row(i) for i in range(97_000)], f, separators=(",", ":"))
