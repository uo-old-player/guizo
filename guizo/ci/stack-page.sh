#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# The way to a module is that of rattle/tests/wasm/run.sh, Copyright 2026 Open Rattle contributors, Apache-2.0.

# Builds guizo/stack/examples/counter_page.rs as a WebAssembly module, and has stack-page.mjs click on its button in a
# Chrome without a window. Nothing is proved.
#
# Usage: stack-page.sh COMPILER NEW_OUTPUT_FOLDER
# COMPILER is a whole `rattle` of exactly these sources, since the program that writes the module reads its files.
# WASM_WRITER is that program, if it is built already. CHROME is the browser, if it is not in the usual place.
set -euo pipefail

usage="usage: stack-page.sh COMPILER NEW_OUTPUT_FOLDER"
compiler=$(realpath -e "${1:?$usage}")
[ ! -e "${2:?$usage}" ] || { echo "error: there is something at $2 already" >&2; exit 2; }
mkdir -p "$2"
out=$(realpath "$2")
here=$(cd "$(dirname "$0")" && pwd)
stack=$(realpath "$here/../stack")
target=wasm32-unknown-unknown
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
mkdir "$work/web" "$work/writer"

cd "$here/../../rattle"
# shellcheck source=/dev/null
source bootstrap/steps.sh
if [ -z "${WASM_WRITER:-}" ]; then
  echo "The program that writes modules"
  [ -x build/cargo/release/antt ] ||
    build_antt antt --config profile.release.lto=false --config profile.release.codegen-units=16
  generate_sources
  compile "$compiler" "$work/writer" compiler/backend/wasm/dev:wasm_dev
  link "$compiler" "$work/writer" wasm_dev
  WASM_WRITER=$work/writer/wasm_dev
fi

echo "The library"
TARGET=$target compile "$compiler" "$work/web" library/std bodies
bodies=()
for crate in $(TARGET=$target crates library/std); do bodies+=("$work/web/$(name "$crate").bodies"); done

# app_crate NAME ROOT USES: compiles a crate, with those that USES names, which has commas.
app_crate() {
  local below step options=()
  for below in core alloc std ${3//,/ }; do
    options+=(--interface "$work/web/$below.interface" --codegen-interface "$work/web/$below.codegen-interface")
  done
  for step in interface codegen-interface bodies; do
    "$compiler" "$step" --target "$target" --library-crates core,os,access,heap,global,alloc,std --crate-name "$1" \
      --edition "$1/2024" --lossy-casts "$1" --output "$work/web/$1.$step" "${options[@]}" "$2"
  done
  bodies+=("$work/web/$1.bodies")
}
echo "The app, and the libraries that it uses"
wanted=" ui ui_state json ui_web "
while IFS=: read -r folder library uses _; do
  [[ $wanted != *" $library "* ]] || app_crate "$library" "$stack/$folder/src/lib.rs" "$uses"
done < <(grep -v '^#' "$stack/crates.txt")
app_crate counter_page "$stack/examples/counter_page.rs" ui,ui_state,json,ui_web

exports=()
for it in ui_start ui_bytes ui_event ui_log ui_clock ui_stop; do exports+=("$it=counter_page::$it"); done
"$WASM_WRITER" "$out/counter.wasm" counter_page::every "${exports[@]}" -- "${bodies[@]}"
cp "$stack/ui-web/src/ui.js" "$out/ui.js"
cp "$stack/examples/counter_page.html" "$out/index.html"
echo "The module has $(stat -c %s "$out/counter.wasm") bytes, and $(gzip -9c "$out/counter.wasm" | wc -c) when compressed"
node "$here/stack-page.mjs" "$out"
