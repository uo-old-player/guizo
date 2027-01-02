#!/usr/bin/env bash
# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0

# build.sh COMPILER LIBDIR OUT LINKER: builds the crate `windows` (library/unproved/windows) and links each program of src/ for
# Windows into OUT/NAME.exe. run.py runs them. COMPILER is a `rattle` (or `bootstrap`), LINKER is the program `link_windows`, and
# LIBDIR holds the standard library built for Windows (see `../imports/build.sh`).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
compiler=$(realpath "$1"); lib=$(realpath "$2"); out=$(realpath -m "$3"); linker=$(realpath "$4")
libs=core,os,access,heap,global,alloc,std,windows
target=(--target x86_64-windows)
options=(); for name in core os access heap global alloc std; do options+=(--interface "$lib/$name.interface" --codegen-interface "$lib/$name.codegen-interface"); done
mkdir -p "$out"

root=$here/../../../library/unproved/windows/src/lib.rt
for step in interface codegen-interface; do
  "$compiler" $step --library-crates $libs --crate-name windows --output "$out/windows.$step" "${target[@]}" "${options[@]}" "$root"
done
"$compiler" object --library-crates $libs --crate-name windows --output "$out/windows.object" --baseline "${target[@]}" "${options[@]}" "$root"

options+=(--interface "$out/windows.interface" --codegen-interface "$out/windows.codegen-interface")
for source in "$here"/src/*.rt; do
  name=$(basename "$source" .rt)
  "$compiler" object --library-crates $libs --crate-name app --output "$out/$name.object" --baseline "${target[@]}" "${options[@]}" "$source"
  "$linker" link --unproved "${target[@]}" --library-crates $libs --crate-name app --output "$out/$name.exe" "$out/$name.object" "$out/windows.object" "$lib"/*.object
  echo "OK   $name"
done
