#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds, on Linux, the test programs of rattle/tests/windows for Windows, with the compiler of this tree. Nothing here
# proves anything, and nothing here runs on Windows: windows_run.py does that, with the folder that this one writes.
#
# stage-one.sh builds the compiler and the linker for Windows. Then come the standard library for Windows, and four groups:
#   small     the programs of rattle/tests/windows and of its folders imports, callbacks, gaps, signal and image. Their
#             scripts also read each file back, and require that what has to be refused is refused.
#   library   the programs of the crate `windows`: calls of any DLL, windows with buttons, starting another program
#   std       the test programs of the standard library, the same that Linux runs
#   programs  the programs of rattle/tests/programs and rattle/tests/library, the same that Linux runs
#
# Usage: windows.sh TOOLCHAIN ANTT OUTPUT_FOLDER [GROUP...]
# The first two are those of stage-one.sh. Without a group, all of them. times.tsv gets the seconds of each step.
# With COMPILER and LINKER, the paths of a compiler and of a `link_windows` that are there already, nothing of stage-one.sh runs.
set -euo pipefail

usage="usage: windows.sh TOOLCHAIN ANTT OUTPUT_FOLDER [GROUP...]"
toolchain=${1:?$usage}
antt=${2:?$usage}
mkdir -p "${3:?$usage}"
out=$(realpath "$3")
shift 3
[ "$#" -gt 0 ] || set -- small library std programs
for group; do
  case $group in small | library | std | programs) ;; *) echo "error: there is no group called $group" >&2 && exit 2 ;; esac
done
here=$(cd "$(dirname "$0")" && pwd)
: > "$out/times.tsv"
if [ -z "${COMPILER:-}" ]; then
  "$here/stage-one.sh" "$toolchain" "$antt" "$out/times.tsv" link_windows
  COMPILER=$here/../../rattle/build/stage1/bootstrap
  LINKER=$here/../../rattle/build/linkers/link_windows
fi
compiler=$(realpath "$COMPILER")
linker=$(realpath "$LINKER")
cd "$here/../../rattle"
tests=$PWD/tests/windows
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# timed NAME COMMAND...: runs it, and writes its seconds down. What it says goes to NAME.log, and is shown when it fails.
# The command is not in an `if` or before a ||, since `set -e` would then ignore what fails within it.
timed() {
  local name=$1 began
  shift
  echo "== $name"
  began=$(date +%s)
  trap 'tail -n 60 "$out/'"$name"'.log" >&2; rm -rf "$work"' EXIT
  "$@" > "$out/$name.log" 2>&1
  trap 'rm -rf "$work"' EXIT
  printf '%s\t%s\n' "$name" "$(($(date +%s) - began))" | tee -a "$out/times.tsv"
}

# It builds the standard library too, which the other groups need.
small() { RATTLE=$compiler bash "$tests/build_check.sh" "$work/small" "$linker"; }
library() { bash "$tests/library/build.sh" "$compiler" "$work/small/std" "$out/library" "$linker"; }
std() { bash "$tests/std/build.sh" "$compiler" "$work/small/std" "$out/std" "$linker"; }
programs() {
  python3 -B "$tests/programs/build.py" --jobs "${JOBS:-$(nproc)}" "$compiler" "$linker" "$PWD" "$out/programs"
  # Two programs list the folder that they run in, which has one file.
  mkdir -p "$out/programs/cwd"
  cp README.md "$out/programs/cwd/"
}

timed small small
for group; do
  [ "$group" = small ] || timed "$group" "$group"
done

# What the machine with Windows takes: the programs, what they read, and what the comparison needs.
for folder in win imports callbacks gaps signal image; do
  mkdir -p "$out/small/$folder"
  find "$work/small/$folder" -maxdepth 1 -type f \( -name '*.exe' -o -name '*.dll' -o -name '*.txt' \) \
    -exec cp -t "$out/small/$folder" {} +
done
find "$out" -type f \( -name '*.object' -o -name '*interface' -o -name '*.key' \) -delete
printf 'commit\t%s\nrattle_tree\t%s\npublished\t%s\n' "$(git rev-parse HEAD)" "$(git rev-parse HEAD:rattle)" \
  "$(sed -n 's/^version: //p' "$toolchain/BUILD-INFO" 2> /dev/null || echo unknown)" > "$out/facts.tsv"
printf 'compiler_sha256\t%s\n' "$(sha256sum "$compiler" | cut -d ' ' -f 1)" >> "$out/facts.tsv"
(cd "$out" && find . -name '*.exe' -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
echo "windows: $(wc -l < "$out/SHA256SUMS") programs for Windows"
