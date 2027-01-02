#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds, on x86-64, test programs for Linux on ARM64, with the compiler of this tree. Nothing here proves anything, and
# nothing here runs on ARM64: rattle/tests/arm64/run.py does that, with the folder that this one writes.
#
# The programs are those of rattle/tests/dialect, rattle/tests/programs and rattle/tests/library, the same that Linux
# runs on x86-64. Their objects are the same too: `link_arm64` turns their code into that of ARM64.
#
# Usage: arm64.sh TOOLCHAIN ANTT OUTPUT_FOLDER
# The first two are those of stage-one.sh. times.tsv gets the seconds of each step.
set -euo pipefail

usage="usage: arm64.sh TOOLCHAIN ANTT OUTPUT_FOLDER"
toolchain=${1:?$usage}
antt=${2:?$usage}
mkdir -p "${3:?$usage}"
out=$(realpath "$3")
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
: > "$out/times.tsv"

"$here/stage-one.sh" "$toolchain" "$antt" "$out/times.tsv" link_arm64
cd "$root/rattle"
compiler=$PWD/build/stage1/bootstrap
began=$(date +%s)
python3 -B tests/windows/programs/build.py --arm64 --jobs "${JOBS:-$(nproc)}" --folders dialect,programs,library \
  "$compiler" build/linkers/link_arm64 "$PWD" "$out" > "$out/build.log" 2>&1 || {
  tail -n 60 "$out/build.log" >&2
  exit 1
}
printf 'programs\t%s\n' "$(($(date +%s) - began))" | tee -a "$out/times.tsv"
rm -rf "$out/crates"

printf 'commit\t%s\nrattle_tree\t%s\npublished\t%s\ncompiler_sha256\t%s\n' "$(git rev-parse HEAD)" "$(git rev-parse HEAD:rattle)" \
  "$(sed -n 's/^version: //p' "$(realpath "$toolchain")/BUILD-INFO" 2> /dev/null || echo unknown)" "$(sha256sum "$compiler" | cut -d ' ' -f 1)" > "$out/facts.tsv"
(cd "$out" && find exe -name '*.arm64' -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
echo "arm64: $(wc -l < "$out/SHA256SUMS") programs for ARM64, and $(grep -c '^\(BUILD\|LINK\)_FAILED' "$out/build.log" || true) that could not be built"
