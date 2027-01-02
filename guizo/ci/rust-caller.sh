#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Builds guizo/ci/rust-caller/lib.rt with a toolchain of Guizo into an archive for C, links it to a program in
# Rust with the rustc of the path, and runs the test of that program. Nothing is proved.
#
# With OUTPUT_FOLDER it writes there what passed, which guizo/stack/record.py puts in the record of the run.
#
# Usage: rust-caller.sh TOOLCHAIN [OUTPUT_FOLDER]
set -euo pipefail

home=$(realpath -e "${1:?usage: rust-caller.sh TOOLCHAIN [OUTPUT_FOLDER]}")
out=${2:+$(realpath -e "$2")}
here=$(cd "$(dirname "$0")/rust-caller" && pwd)
compiler=$home/bin/rattle
layout() { sed -n "s/^$1=//p" "$home/toolchain/steps/layout"; }
std=$home/toolchain/root/$(layout BIN)/library
libraries=$(layout LIBRARY)
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT

interfaces=() exports=() objects=()
for one in core alloc std; do
  interfaces+=(--interface "$std/$one/$one.rti" --codegen-interface "$std/$one/$one.rtc")
done
for one in ${libraries//,/ }; do
  exports+=("$std/$one/$one.rtg")
  objects+=("$std/$one/$one.rts")
done

common=(--library-crates "$libraries" --crate-name called)
"$compiler" interface "${common[@]}" --output "$work/called.rti" --codegen-output "$work/called.rtc" "${interfaces[@]}" "$here/lib.rt"
"$compiler" bodies "${common[@]}" --output "$work/called.rtb" --export-output "$work/called.rtg" "${interfaces[@]}" "$here/lib.rt"
"$compiler" object "${common[@]}" --output "$work/called.rto" "$work/called.rtb" "${exports[@]}"
# `imports` writes an object with the names of the exported functions and of the foreign ones. rustc links the
# program with it, and `link --image` then adds the code of the library to that program.
"$compiler" imports "${common[@]}" --output "$work/imports.o" "${objects[@]}" "$work/called.rto"
rustc --edition 2024 --test -C link-arg="$work/imports.o" "$here/main.rs" -o "$work/image"
"$compiler" link --unproved "${common[@]}" --image "$work/image" --output "$work/caller" "${objects[@]}" "$work/called.rto"
"$work/caller"
# The script ends above when the test fails.
[ -z "$out" ] || echo "ok rust_caller::a_program_in_rust_calls_a_library_made_with_guizo" > "$out/rust-caller.results"
