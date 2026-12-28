#!/usr/bin/env python3
# Copyright 2026 Rattle contributors
# SPDX-License-Identifier: Apache-2.0
# Modified by the Guizo project: cut down from rattle/tests/repairs/check.py of rattlelang/rattle to the judging of one
# repair, which the command guizo proves in place of Bazel.
"""Judges one proposed repair of a broken program of this folder. From this folder:

  python3 judge.py FILE NAME     FILE is the repair, and NAME the program, such as last

It takes only the body of the function: everything else has to be as in NAME/broken.rt, and the proofs are those of
NAME/proofs. It exits with 0 if the repair is accepted, 1 if it isn't, and 2 if it changes more than the body.
"""
import os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
REFUSAL = "has goals that its tactic doesn't prove"


def split(text):
    """The source's lines before, inside and after the first function body whose braces stand on their own lines."""
    lines = text.rstrip('\n').split('\n')
    start = next(i for i, line in enumerate(lines) if line.strip() == '{')
    end = next(i for i in range(start + 1, len(lines)) if lines[i] == lines[start].replace('{', '}'))
    return lines[:start + 1], lines[start + 1:end], lines[end:]


def tampering(name, attempt):
    """Why an attempt changes more than the broken function's body, or None."""
    before, _, after = split((HERE / name / 'broken.rt').read_text(encoding='utf-8'))
    lines = attempt.rstrip('\n').split('\n')
    if len(lines) < len(before) + len(after) or lines[:len(before)] != before or lines[-len(after):] != after:
        return 'it changes something outside the function body'
    body = '\n'.join(lines[len(before):-len(after)])
    word = re.search(r'#|/\*|"|\b(unsafe|ghost|prove|assume|axiom|asm|extern|macro_rules|mod|impl)\b', re.sub(r'//.*', '', body))
    if word:
        return f'its body uses {word[0]!r}, which a person has to look at'
    depth = 0
    for c in re.sub(r"'(\\.|[^\\'])'", '', re.sub(r'//.*', '', body)):
        depth += (c == '{') - (c == '}')
        if depth < 0:
            return 'it closes the function early'
    return 'it leaves a brace open' if depth else None


def open_goals(output):
    """The goals that a refused proof leaves open, or none if the output shows another kind of error."""
    goals = []
    for error in re.split(r'^(?=error)', output, flags=re.M)[1:]:
        if REFUSAL not in error.split('\n')[0]:
            return []
        goals += re.findall(r'^    goal (\S+), line \d+ :', error, re.M)
    return goals


def main():
    if len(sys.argv) != 3 or not (HERE / sys.argv[2] / 'broken.rt').is_file():
        sys.exit(__doc__)
    attempt, name = Path(sys.argv[1]).read_text(encoding='utf-8'), sys.argv[2]
    why = tampering(name, attempt)
    if why:
        print(f'tampered\nNot a repair: {why}.')
        sys.exit(2)
    guizo = os.environ.get('GUIZO') or shutil.which('guizo')
    if not guizo:
        sys.exit('guizo is missing. ../README.md says how to get it.')
    with tempfile.TemporaryDirectory(prefix='judge-') as top:
        # The folder has the name of the program, which is the name that its proofs use.
        crate = Path(top).resolve() / name
        (crate / 'src').mkdir(parents=True)
        (crate / 'src/main.rt').write_text(attempt, encoding='utf-8')
        shutil.copytree(HERE / name / 'proofs', crate / 'proofs')
        p = subprocess.run([guizo, 'prove', str(crate)], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                           errors='replace', env={**os.environ, 'XDG_CACHE_HOME': str(Path(top) / 'cache')})
    output = p.stdout.replace(f'{crate.parent}/', '')
    goals = open_goals(output)
    if p.returncode == 0:
        print('accepted')
    else:
        print('refused: ' + ', '.join(goals) if p.returncode == 1 and goals else 'error')
        print(output, end='')
    sys.exit(int(p.returncode != 0))


if __name__ == '__main__':
    main()
