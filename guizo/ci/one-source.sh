#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds guizo/stack/examples/csv_to_json.rs from its one source, and asks what it says. rustc builds it on any system,
# and the compiler of Guizo as well where its toolchain is given, which is on Linux on x86-64 alone. The wanted text and
# the wanted status stand below once, so a system where this passes says what every other one says.
#
# Usage: one-source.sh NEW_OUTPUT_FOLDER [TOOLCHAIN]
# (macOS has Bash 3.2, so nothing here needs a newer one.)
set -euo pipefail

usage="usage: one-source.sh NEW_OUTPUT_FOLDER [TOOLCHAIN]"
stack=$(cd "$(dirname "$0")/../stack" && pwd)
[ ! -e "${1:?$usage}" ] || { echo "error: there is something at $1 already" >&2; exit 2; }
mkdir -p "$1"
out=$(cd "$1" && pwd)
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
kinds=rust
failures=0
asked=0
fail() {
  echo "error: $*" >&2
  failures=$((failures + 1))
}

for name in csv json; do
  rustc --edition 2024 --crate-type rlib --crate-name "$name" "$stack/$name/src/lib.rs" -o "$work/lib$name.rlib"
done
rustc --edition 2024 --extern "csv=$work/libcsv.rlib" --extern "json=$work/libjson.rlib" \
  "$stack/examples/csv_to_json.rs" -o "$work/rust"
if [ $# -gt 1 ]; then
  GUIZO_HOME=$2 "$stack/build.sh" "$stack/examples/csv_to_json.rs" "$work/guizo" csv json
  kinds="guizo rust"
fi

# says NAME STATUS INPUT WANTED: each program must end with the status, and print the wanted text.
says() {
  local name=$1 kind status
  for kind in $kinds; do
    status=0
    printf '%b' "$3" | "$work/$kind" > "$out/$name.$kind.out" 2>&1 || status=$?
    [ "$status" = "$2" ] || fail "$name, $kind: it ended with $status, and not with $2"
    printf '%b' "$4" | cmp - "$out/$name.$kind.out" || fail "$name, $kind: it printed something else"
    asked=$((asked + 1))
  done
}
says records 0 'name,said\nAna,"yes, ""now"""\nJosé,\n' '{"name":"Ana","said":"yes, \\"now\\""}\n{"name":"José","said":""}\n'
says no-last-line-break 0 'a,b\r\n1,2' '{"a":"1","b":"2"}\n'
says no-records 0 'a,b\n' ''
says open-quote 1 'a,b\n1,"2\n' 'csv_to_json: line 3: UnterminatedQuote\n'
says one-name-twice 1 'a,a\n1,2\n' 'csv_to_json: record 1: two columns are called a\n'
says too-few 1 'a,b\n1,2\n3\n' 'csv_to_json: record 2: 1 fields under 2 columns\n'

echo "$(uname -s) on $(uname -m), $(rustc --version): $asked answers of $kinds, $failures not as wanted"
[ "$failures" = 0 ]
