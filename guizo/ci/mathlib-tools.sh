#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Builds AnTT and the translator of antt/mathlib/tools, gets Lean, and runs the tests of the translator:
# what is false must be refused and what is true must pass. Mathlib is not used. The test of reach.py runs first. Linux on x86-64 only.
# Usage: mathlib-tools.sh WORK_FOLDER, which must be empty or absent.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "${1:?usage: mathlib-tools.sh WORK_FOLDER}"
work=$(cd "$1" && pwd)

# The tool that copies the part of the library which a project imports. It needs Python alone.
python3 "$root/antt/mathlib/tools/test_reach.py"

# Lean's own release. The SHA-256 is the digest that GitHub gives for this file of the release
# v4.35.0 of leanprover/lean4, read on 2026-12-27.
lean="lean-4.35.0-linux"
url=https://github.com/leanprover/lean4/releases/download/v4.35.0/$lean.tar.zst
sha256=7289597a44543246c9227b8cae501767e095ce17f6d448b95fc4a8dc97268f6d

curl --proto '=https' --tlsv1.2 -sSfL --retry 3 -o "$work/$lean.tar.zst" "$url"
echo "$sha256  $work/$lean.tar.zst" | sha256sum --check
tar --zstd -xf "$work/$lean.tar.zst" -C "$work"
rm "$work/$lean.tar.zst"
export PATH=$work/$lean/bin:$PATH
lean --version

# AnTT, by the same recipe as the workflow antt-build. It leaves antt and antt-core in antt/target/release,
# where the tests look for them.
"$root/guizo/ci/antt-build.sh" "$work/antt"

# From antt/, so that cargo takes the toolchain of antt/rust-toolchain.toml. The translator has no
# dependencies, so nothing is fetched.
cd "$root/antt"
cargo test --release --locked --offline --manifest-path mathlib/tools/translate/Cargo.toml \
  --target-dir "$work/unit"

status=0
mathlib/tools/translate/tests/run.sh "$work/tests" 2>&1 | tee "$work/tests.log" || status=$?
if [ "$status" != 0 ]; then
  # The end of the log of each test that went wrong.
  sed -n 's/^WRONG: .* (\(.*\.log\))$/\1/p' "$work/tests.log" | sort -u |
    while IFS= read -r log; do
      echo "== $log"
      tail -n 30 "$log"
    done
fi
exit "$status"
