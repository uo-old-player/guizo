#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds RattleSQL (https://github.com/RattleSQL/RattleSQL, MIT), a reader of SQLite files written in
# Rattle, with the published compiler of Guizo, and runs its tests. Then it reads a small database that
# the sqlite3 of the machine makes here, and compares each answer with the one of sqlite3, line by line.
# It is the first step of issue 351. Nothing of RattleSQL is copied into this repository, and nothing
# is proved: every build here is --unproved.
#
# The programs are built as tools/build of RattleSQL builds them, with one difference: the library is the
# compiled one of the toolchain. The tests are those that its workflow runs on each push. Its own make
# targets are not used, because they download another compiler.
#
# The summary tells three things apart:
#   refused       the compiler did not build a program. Each file and message is listed.
#   failed        a test failed, or an answer differs from the one of sqlite3.
#   not measured  something this script needs was missing, or did not end.
# The exit status is 3 if anything was refused, else 1 if anything failed, else 4 if anything was not
# measured, else 0. 2 is a wrong use.
#
# Usage: rattlesql.sh NEW_OUTPUT_FOLDER
# RATTLESQL_TOOLCHAIN names a toolchain that is already unpacked, so that none is downloaded.
# RATTLESQL_REPOSITORY and RATTLESQL_COMMIT name another source. RATTLESQL_TIMEOUT is the seconds that
# one build or one suite may take.
set -uo pipefail
export LC_ALL=C.UTF-8

usage="usage: rattlesql.sh NEW_OUTPUT_FOLDER"
here=$(cd "$(dirname "$0")" && pwd)
repository=${RATTLESQL_REPOSITORY:-https://github.com/RattleSQL/RattleSQL}
# A SHA-256 commit: the repository uses that object format.
commit=${RATTLESQL_COMMIT:-e57656271131d66cd8a13f42d212b327ca3675152859e6174897bc79a64f72b8}
limit=${RATTLESQL_TIMEOUT:-1200}

[ $# = 1 ] || { echo "$usage" >&2; exit 2; }
[ ! -e "$1" ] || { echo "error: there is something at $1 already" >&2; exit 2; }
mkdir -p "$1/log" || exit 2
out=$(cd "$1" && pwd)
work=$(mktemp -d) || exit 2
trap 'rm -rf "$work"' EXIT
source=$work/source

# One line for each thing that was done: its name, then built, passed, refused, failed or not measured,
# then what there is to say.
: > "$out/results.tsv"
: > "$out/refused.tsv"
note() { printf '%s\t%s\t%s\n' "$1" "$2" "$(printf '%s' "${3:-}" | tr '\t\n|' '   ' | cut -c1-300)" | tee -a "$out/results.tsv"; }

finish() {
  local status=0
  grep -q $'\tnot measured\t' "$out/results.tsv" && status=4
  grep -q $'\tfailed\t' "$out/results.tsv" && status=1
  grep -q $'\trefused\t' "$out/results.tsv" && status=3
  {
    echo "## RattleSQL with the compiler of Guizo"
    echo
    echo "Source: $repository at \`$commit\`. Compiler: ${version:-unknown}. Nothing here is proved."
    echo
    echo "| What | Result | Detail |"
    echo "|---|---|---|"
    awk -F '\t' '{ printf "| %s | %s | %s |\n", $1, $2, $3 }' "$out/results.tsv"
    if [ -s "$out/refused.tsv" ]; then
      echo
      echo "### What the compiler refused"
      echo
      echo "The compiler stops after some errors, so files that are not here may still be refused."
      echo
      echo '```'
      sort -u "$out/refused.tsv"
      echo '```'
    fi
    if [ -s "$out/differences.txt" ]; then
      echo
      echo "### Answers that differ from those of sqlite3"
      echo
      echo '```'
      head -n 60 "$out/differences.txt"
      echo '```'
    fi
  } > "$out/summary.md"
  cat "$out/summary.md"
  exit $status
}

stop() {
  note "$1" "not measured" "$2"
  finish
}

# ---- what is needed -------------------------------------------------------------------------------------
for tool in git python3 timeout; do
  command -v "$tool" > /dev/null || stop machine "there is no $tool"
done

home=${RATTLESQL_TOOLCHAIN:-}
if [ -z "$home" ]; then
  home=$("$here/stack-toolchain.sh" "$work/toolchain" 2> "$out/log/toolchain.log") ||
    stop toolchain "the published compiler did not come: $(tail -n 1 "$out/log/toolchain.log")"
fi
compiler=$home/bin/rattle
layout() { sed -n "s/^$1=//p" "$home/toolchain/steps/layout" 2> /dev/null; }
libraries=$(layout LIBRARY)
std=$home/toolchain/root/$(layout BIN)/library
[ -x "$compiler" ] && [ -n "$libraries" ] && [ -f "$std/std/std.rti" ] || stop toolchain "there is no toolchain in $home"
# The programs are built from the folder of the source, so the toolchain needs its whole path.
home=$(cd "$home" && pwd) || stop toolchain "there is no folder $home"
compiler=$home/bin/rattle
std=$home/toolchain/root/$(layout BIN)/library
version=$(sed -n 's/^version: //p' "$home/BUILD-INFO" 2> /dev/null)

fetch() {
  git init -q --object-format=sha256 "$source" &&
    git -C "$source" fetch -q --no-tags --depth 1 "$repository" "$commit" &&
    git -C "$source" checkout -q --detach FETCH_HEAD &&
    [ "$(git -C "$source" rev-parse HEAD)" = "$commit" ]
}
fetch > "$out/log/fetch.log" 2>&1 || stop source "the commit did not come: $(tail -n 1 "$out/log/fetch.log")"
mkdir -p "$source/.local"

# ---- the three programs ---------------------------------------------------------------------------------
engine=("wire=wire/src/lib.rt,core" "engine=src/lib.rt,core,std,wire")
writers=("${engine[@]}" "images=writer/src/lib.rt,core,std,wire")

# refused_lines LOG: one line for each error, with the place that the compiler shows for it.
refused_lines() {
  awk '
    /^error: could not compile/ { next }
    /^error/ { if (said != "") print "(no file)\t" said; said = $0; next }
    said != "" && /^ *--> / { sub(/^ *--> /, ""); print $0 "\t" said; said = "" }
    END { if (said != "") print "(no file)\t" said }
  ' "$1"
}

# build NAME CRATE...: the program .local/NAME, from those crates, the last of them with its main.
build() {
  local name=$1 one status=0 log=$out/log/$1.build words
  shift
  words=(build --unproved --library-crates "$libraries" --crate-name "$name" --output "$source/.local/$name")
  for one in ${libraries//,/ }; do words+=("$one=$std/$one/$one.rti"); done
  (cd "$source" && timeout "$limit" "$compiler" "${words[@]}" "$@") > "$log" 2>&1 || status=$?
  if [ $status = 0 ] && [ -x "$source/.local/$name" ]; then
    note "build $name" built
  elif [ $status = 0 ]; then
    note "build $name" "not measured" "the compiler ended well and wrote no program"
  elif [ $status = 124 ] || [ $status -ge 128 ] || ! grep -q '^error' "$log"; then
    note "build $name" "not measured" "the compiler ended with $status: $(tail -n 1 "$log")"
  else
    refused_lines "$log" >> "$out/refused.tsv"
    note "build $name" refused "$(grep -m1 '^error' "$log" || tail -n 1 "$log")"
  fi
}

build rattlesql "${engine[@]}" rattlesql=src/main.rt,core,std,engine
build writer "${writers[@]}" scripts=writer/src/script.rt,core,std,engine,images writer=writer/src/main.rt,core,std,images,scripts
build transactions "${writers[@]}" scripts=writer/src/script.rt,core,std,engine,images \
  transactions=transactions/src/main.rt,core,std,engine,images,scripts,wire

# ---- the tests of RattleSQL -----------------------------------------------------------------------------
# run NAME PROGRAMS KIND WORD...: runs the words in the source, if the programs are there. KIND is unittest
# for a suite that must say how many tests it ran, and script for one that only has its exit status.
run() {
  local name=$1 programs=$2 kind=$3 one status=0 count log=$out/log/$1.log said
  shift 3
  for one in $programs; do
    [ -x "$source/.local/$one" ] || { note "$name" "not measured" "there is no program $one"; return; }
  done
  (cd "$source" && PYTHONDONTWRITEBYTECODE=1 RATTLESQL_BIN=.local/rattlesql RATTLESQL_WRITER=.local/writer \
    RATTLESQL_TX=.local/transactions timeout "$limit" "$@") > "$log" 2>&1 < /dev/null || status=$?
  said=$(tail -n 1 "$log")
  if [ "$kind" = unittest ]; then
    count=$(sed -nE 's/^Ran ([0-9]+) tests? in .*/\1/p' "$log" | tail -n 1)
    said="${count:-no} tests ran. $said"
  fi
  if [ $status = 124 ] || [ $status -ge 128 ]; then
    note "$name" "not measured" "it ended with $status. $said"
  elif [ "$kind" = unittest ] && [ "${count:-0}" = 0 ]; then
    note "$name" "not measured" "$said"
  elif [ $status = 0 ]; then
    note "$name" passed "$said"
  else
    note "$name" failed "$said"
    grep -E '^(FAIL|ERROR):' "$log" | head -n 20
  fi
}

run tests rattlesql unittest python3 -m unittest discover -s tests -v
run matrix rattlesql script python3 tools/matrix.py
run indexes rattlesql script python3 tools/indexes.py
run scale rattlesql script python3 tools/scale.py
run demo rattlesql script python3 examples/demo.py
run writer "rattlesql writer" unittest python3 -m unittest discover -s writer -v
run crash "rattlesql transactions" unittest python3 -m unittest discover -s transactions -v
run power "rattlesql transactions" script python3 transactions/power.py

# ---- a database that the sqlite3 of the machine makes ---------------------------------------------------
# Pages of 512 bytes, so that the table has interior pages and the long text has overflow pages.
make_database() {
  sqlite3 -batch -bail "$work/moons.db" << 'END'
PRAGMA page_size=512;
CREATE TABLE moons(id INTEGER PRIMARY KEY, name TEXT, planet INTEGER, radius REAL, data BLOB);
CREATE INDEX by_planet ON moons(planet);
WITH RECURSIVE n(i) AS (VALUES(1) UNION ALL SELECT i+1 FROM n WHERE i<600)
INSERT INTO moons SELECT i, 'moon ' || i, i%9, i*0.25,
  CASE WHEN i%7=0 THEN NULL ELSE CAST('data ' || i AS BLOB) END FROM n;
INSERT INTO moons VALUES(-9223372036854775808, 'Titã "月" \ 🌙', NULL, NULL, x'');
INSERT INTO moons VALUES(-1, '', 9223372036854775807, -2.0, x'00ff10');
INSERT INTO moons VALUES(9223372036854775807, printf('%.3000c','x'), -9223372036854775808, 0.0, zeroblob(2000));
END
}

blob="json(CASE WHEN data IS NULL THEN 'null' ELSE '{\"hex\":\"' || lower(hex(data)) || '\"}' END)"
compared=0
different=0
: > "$out/differences.txt"
# compare COLUMNS JSON_COLUMNS REST: the query `SELECT COLUMNS REST` of RattleSQL, against the same rows
# of sqlite3 written as JSON.
compare() {
  local sql="SELECT $1 $3" theirs="SELECT json_array($2) $3"
  if ! sqlite3 -batch -bail -noheader -list "$work/moons.db" "$theirs" > "$work/sqlite.txt" 2> "$work/sqlite.err" ||
    [ ! -s "$work/sqlite.txt" ]; then
    note "read: $sql" "not measured" "sqlite3 gave no rows: $(tail -n 1 "$work/sqlite.err")"
    return
  fi
  if ! timeout 60 "$source/.local/rattlesql" "$work/moons.db" "$sql" > "$work/rattlesql.txt" 2> "$work/rattlesql.err"; then
    note "read: $sql" failed "$(tail -n 1 "$work/rattlesql.err")"
    return
  fi
  compared=$((compared + 1))
  if ! cmp -s "$work/sqlite.txt" "$work/rattlesql.txt"; then
    different=$((different + 1))
    { echo "== $sql (< sqlite3, > RattleSQL)"; diff "$work/sqlite.txt" "$work/rattlesql.txt" | head -n 10 | cut -c1-200; } \
      >> "$out/differences.txt"
    note "read: $sql" failed "the answer differs from the one of sqlite3"
  else
    note "read: $sql" passed "$(wc -l < "$work/sqlite.txt") equal lines"
  fi
}

if [ ! -x "$source/.local/rattlesql" ]; then
  note "read" "not measured" "there is no program rattlesql"
elif ! command -v sqlite3 > /dev/null; then
  note "read" "not measured" "there is no sqlite3"
elif ! make_database 2> "$out/log/database.log"; then
  note "read" "not measured" "sqlite3 did not make the database: $(tail -n 1 "$out/log/database.log")"
else
  all="id, name, planet, radius, data"
  json="id, name, planet, radius, $blob"
  compare "$all" "$json" "FROM moons ORDER BY id"
  compare "$all" "$json" "FROM moons WHERE id = 128"
  compare "id, planet" "id, planet" "FROM moons WHERE planet = 3 ORDER BY id"
  compare "id, name" "id, name" "FROM moons WHERE id BETWEEN 10 AND 20 ORDER BY id DESC"
  compare "planet, count(*), sum(radius)" "planet, count(*), sum(radius)" "FROM moons GROUP BY planet ORDER BY planet"
  echo "$compared queries compared, $different of them differ"
fi
finish
