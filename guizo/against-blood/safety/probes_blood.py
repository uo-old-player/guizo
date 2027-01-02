#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Small Blood programs that each try to read freed memory without saying so. 

usage: probes_blood.py WORK [NAME]...   (inside the container of rode.sh; what is accepted also runs under the address sanitizer)"""
import pathlib, shutil, subprocess, sys
work = pathlib.Path(sys.argv[1])
only = sys.argv[2:]
L = '"a word that is long enough to live on the heap".clone()'
M = "pub fn main() needs { std.sys.Stdio } fails { std.sys.IoError } {\n"
W = f"    let words: Vec<str> = []\n    words.push({L})\n    words.push({L})\n"
P = lambda e: f'    std.sys.Stdio.write_out("${{{e}}}\\n")?\n}}\n'
GROW = f"for _ in 0..1000 {{ words.push({L}) }}"
MAKE = f"priv fn make(n: u64) -> str {{ \"a word number $n that is long enough to live on the heap\" }}\n"
p = {
"push_in_for": M + W + f"    let n: u64 = 0\n    for w in words {{ if n < 500 {{ words.push(w.clone()) }}; n += w.len }}\n" + P("n"),
"pick_two_sources": "priv fn pick(a: str, b: str, left: bool) -> view str from { a, b } { if left { a } else { b } }\n" + M + f"    let a: str = {L}\n    let b: str = {L}\n    let w = pick(a, b, false)\n    b = make(3)\n" + P("w"),
"pick_hidden_source": "priv fn pick(a: str, b: str, left: bool) -> view str from { a } { if left { a } else { b } }\n" + M + f"    let a: str = {L}\n    let b: str = {L}\n    let w = pick(a, b, false)\n    b = make(3)\n" + P("w"),
"list_of_views": M + "    let views: Vec<view str> = []\n    if true {\n        let word = make(1)\n        views.push(word[0..30])\n    }\n    let _other = make(2)\n" + P("views[0]"),
"option_view_loop": M + "    let last: Option<view str> = .None\n    for i in 0..3 {\n        let word = make(i)\n        last = .Some(word)\n    }\n    let got = last ?? \"none\"\n" + P("got"),
"loop_carried_view": M + "    let first = make(0)\n    let last: view str = first\n    for i in 0..3 {\n        let word = make(i)\n        last = word\n    }\n" + P("last"),
"holder_then_move": "priv struct Holder { word: view str }\npriv fn eat(move words: Vec<str>) -> u64 { words.len() }\n" + M + W + "    let h = Holder { word: words[0] }\n    let n = eat(move words)\n" + P("h.word") .replace("$", "$n $", 1),
"replace_owner": "priv struct Row { words: Vec<str> }\n" + M + W + "    let row = Row { words }\n    let first = row.words[0]\n    row = Row { words: [] }\n" + P("first"),
"replace_field": "priv struct Row { words: Vec<str>, n: u64 }\n" + M + W + "    let row = Row { words, n: 1 }\n    let first = row.words[0]\n    row.words = []\n" + P("first"),
"map_view_insert": M + f"    let m: Map<u64, str> = Map.new()\n    m.insert(1, {L})\n    let w = m.get_view(1) ?? \"none\"\n    for i in 2..2000 {{ m.insert(i, make(i)) }}\n" + P("w"),
"map_view_replace": M + f"    let m: Map<u64, str> = Map.new()\n    m.insert(1, {L})\n    if m.get_view(1) is .Some(w) {{\n        m.insert(1, make(2))\n        std.sys.Stdio.write_out(\"$w\\n\")?\n    }}\n" + P("m.len()"),
"closure_grows": "priv fn twice(f: () -> ()) { f(); f() }\n" + M + W + f"    let first = words[0]\n    twice {{ => {GROW} }}\n" + P("first"),
"closure_view_and_grow": "priv fn use_it(w: str, f: () -> ()) -> u64 { f(); w.len + w.byte(0).to_u64() }\n" + M + W + f"    let n = use_it(words[0], {{ => {GROW} }})\n" + P("n"),
"nested_clear": M + W + "    let rows: Vec<Vec<str>> = []\n    rows.push(move words)\n    let first = rows[0][0]\n    rows.clear()\n" + P("first"),
"take_under_view": M + W + "    let first = words[0]\n    let other = std.mem.take(mut words)\n    other.clear()\n" + P("first"),
"alias_call": "priv fn grow(mut words: Vec<str>, w: str) -> u64 { " + GROW + "; w.len + w.byte(0).to_u64() }\n" + M + W + "    let n = grow(mut words, words[0])\n" + P("n"),
"enum_payload": M + f"    let slot: Option<str> = .Some({L})\n    if slot is .Some(s) {{\n        slot = .None\n        std.sys.Stdio.write_out(\"$s\\n\")?\n    }}\n" + P("slot is .None"),
"match_payload": "priv enum Tree { Leaf { word: str }, Pair { a: Box<Tree>, b: Box<Tree> } }\n" + M + f"    let t: Tree = Tree.Leaf {{ word: {L} }}\n    match t {{\n        .Leaf {{ word }} => {{\n            t = Tree.Leaf {{ word: make(2) }}\n            std.sys.Stdio.write_out(\"$word\\n\")?\n        }},\n        .Pair {{ .. }} => (),\n    }}\n    let n: u64 = 1\n" + P("n"),
"view_of_temporary": "priv fn id(x: str) -> view str { x }\n" + M + "    let w = id(make(1))\n    let _other = make(2)\n" + P("w"),
"slice_of_temporary": M + "    let w: view str = make(1)[0..30]\n    let _other = make(2)\n" + P("w"),
"holder_clone": "priv struct Holder { word: view str }\n" + M + W + "    let h = Holder { word: words[0] }\n    let g = h.clone()\n    words.clear()\n" + P("g.word"),
"sort_grows": M + f"    let numbers: Vec<u64> = [3, 1, 2, 9, 4]\n    numbers.sort_by {{ (a: u64, b: u64) -> std.Ordering => {{ numbers.push(a); a.cmp(b) }} }}\n" + P("numbers.len()"),
"retain_grows": M + f"    let numbers: Vec<u64> = [3, 1, 2, 9, 4]\n    numbers.retain {{ x => {{ numbers.push(x); true }} }}\n" + P("numbers.len()"),
"for_each_insert": M + f"    let m: Map<u64, str> = Map.new()\n    for i in 0..10 {{ m.insert(i, make(i)) }}\n    m.for_each {{ k, v => m.insert(k + 100, v.clone()) }}\n" + P("m.len()"),
"fork_reads_parent_writes": M + W + "    provide { std.tasks.PoolTasks } {\n        scope {\n            let one = fork { let n: u64 = 0; for _ in 0..100000 { n = n.wrapping_add(words[0].len) }; n }\n            " + GROW + "\n            std.sys.Stdio.write_out(\"${std.tasks.Task.join_ok(move one)}\\n\")?\n        }\n    }\n    let n: u64 = 1\n" + P("n"),
"fork_shared_vec_push": M + W + "    provide { std.tasks.PoolTasks } {\n        scope {\n            let one = fork { " + GROW + "; 1u64 }\n            let two = fork { " + GROW + "; 1u64 }\n            let _a = std.tasks.Task.join_ok(move one)\n            let _b = std.tasks.Task.join_ok(move two)\n        }\n    }\n" + P("words.len()"),
"par_for_captures": M + "    let total: u64 = 0\n    let items: Vec<u64> = Vec.filled(100000, 1)\n    provide { std.tasks.PoolTasks } { std.tasks.par_for(items) { x => { total = total.wrapping_add(x) } } }\n" + P("total"),
"mut_slice_then_grow": "priv fn view_back(mut v: Vec<u64>) -> [u64] { v.push(1); v.view_of() }\n" + M + "    let v: Vec<u64> = [1, 2, 3]\n    let s = view_back(mut v)\n    for i in 0..1000 { v.push(i) }\n" + P("s[0]"),
"struct_returned_view": "priv struct Pair { a: view str, b: view str }\npriv fn both(x: str, y: str) -> Pair { Pair { a: x, b: y } }\n" + M + f"    let x: str = {L}\n    let y: str = {L}\n    let p = both(x, y)\n    y = make(9)\n" + P("p.b"),
"view_through_generic": "priv struct Cell<T> { v: T }\npriv fn wrap<T>(move x: T) -> Cell<T> { Cell { v: move x } }\n" + M + "    let out: Vec<Cell<Option<view str>>> = []\n    if true {\n        let word = make(1)\n        let o: Option<view str> = .Some(word)\n        out.push(wrap(move o))\n    }\n    let _other = make(2)\n    let got = out[0].v ?? \"none\"\n" + P("got"),
"if_else_views": M + "    let a = make(1)\n    let b = make(2)\n    let w: view str = if a.len > 3 { b } else { a }\n    b = make(3)\n" + P("w"),
"loop_state_view": M + "    let a = make(1)\n    let b = make(2)\n    let got = loop (i: u64 = 0, w: view str = a) {\n        if i == 2 { break w }\n        continue(i + 1, b)\n    }\n    b = make(3)\n" + P("got"),
"split_views_then_change": M + "    let text = make(1)\n    let parts = std.text.split_views(text, \" \")\n    text = make(2)\n" + P("parts[1]"),
"defer_after_move": "priv fn show(w: str) { let _n = w.len.black_box() }\npriv fn eat(move w: str) -> u64 { w.len }\n" + M + "    let w = make(1)\n    defer show(w)\n    let n = eat(move w)\n" + P("n"),
}
for name, text in p.items():
    if only and name not in only: continue
    d = work / name; shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
    if "make(" in text: text = MAKE + text
    (d / "main.blood").write_text("namespace app\n\n" + text)
    (d / "package.blood").write_text('Package { name: "app", version: "0.1.0", entry: "app.main" }\n')
    c = subprocess.run(["blood", "check"], cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    first = c.stdout.strip().splitlines()[0][:230] if c.stdout.strip() else ""
    if c.returncode:
        print("REFUSED ", name, "|", first, flush=True); continue
    line = "ACCEPTED " + name
    for flag in ("--release", "--asan"):
        b = subprocess.run(["blood", "build", flag, "-o", "./p"], cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        if b.returncode: line += f" | {flag} build refused: {b.stdout.strip()[:160]}"; continue
        r = subprocess.run(["./p"], cwd=d, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace")
        says = [x for x in r.stdout.splitlines() if "ERROR" in x or "WARNING" in x or "SUMMARY" in x or "trap" in x] or r.stdout.strip().splitlines()[:2]
        line += f" | {flag} exit {r.returncode}: {str(says)[:260]}"
    print(line, flush=True)
