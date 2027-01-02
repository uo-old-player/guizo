#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Opens guizo/stack/examples/counter_window.rs on a screen that is not real, and clicks on it as a mouse does.
# Four clicks up and one down have to give exactly the window of one that starts from four and gets one down. It is built
# with the published compiler and with rustc, and both have to pass.
#
# Usage: stack-window.sh TOOLCHAIN NEW_OUTPUT_FOLDER
# It needs Xvfb, xdotool and Python. The pictures stay in the output folder, as PNG.
set -euo pipefail

usage="usage: stack-window.sh TOOLCHAIN NEW_OUTPUT_FOLDER"
here=$(cd "$(dirname "$0")" && pwd)
stack=$(realpath "$here/../stack")
GUIZO_HOME=$(realpath -e "${1:?$usage}")
export GUIZO_HOME
[ ! -e "${2:?$usage}" ] || { echo "error: there is something at $2 already" >&2; exit 2; }
mkdir -p "$2"
out=$(realpath "$2")
work=$(mktemp -d)
screen='' app=''
end() {
  [ -z "$app" ] || kill "$app" 2> /dev/null || true
  [ -z "$screen" ] || kill "$screen" 2> /dev/null || true
  wait 2> /dev/null || true
  rm -rf "${work:?}"
}
trap end EXIT

"$stack/build.sh" "$stack/examples/counter_window.rs" "$work/guizo" ui ui-state ui-window
externs=()
while IFS=: read -r folder name _; do
  [[ " ui ui_state ui_window " == *" $name "* ]] || continue
  rustc --edition 2024 -L "$work" ${externs[@]+"${externs[@]}"} --crate-type rlib --crate-name "$name" \
    "$stack/$folder/src/lib.rs" -o "$work/lib$name.rlib"
  externs+=(--extern "$name=$work/lib$name.rlib")
done < <(grep -v '^#' "$stack/crates.txt")
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/examples/counter_window.rs" -o "$work/rust"

# The server chooses a number that is free, and keeps what it shows in a file.
mkdir "$work/screen"
Xvfb -displayfd 3 -screen 0 1280x800x24 -nolisten tcp -extension GLX -fbdir "$work/screen" 3> "$work/number" 2> "$out/xvfb.log" &
screen=$!
for _ in $(seq 100); do
  [ ! -s "$work/number" ] || break
  sleep 0.1
done
DISPLAY=:$(cat "$work/number")
export DISPLAY
[ "$DISPLAY" != : ] || { echo "error: the screen did not start" >&2; exit 1; }

cat > "$work/picture.py" << 'END'
# Turns the file of Xvfb, which is in the format of xwd, into a PNG of the window at the corner of the screen.
import struct
import sys
import zlib

source, target, width, height, places = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5:]
data = open(source, "rb").read()
head = struct.unpack(">25I", data[:100])
size, line, colours = head[0], head[12], head[19]
start = size + colours * 12
rows = b""
seen: dict[str, list[tuple[int, int]]] = {it: [] for it in places}
for y in range(height):
    row = data[start + y * line : start + y * line + width * 4]
    pixels = bytearray(width * 3)
    # The bytes of a pixel are blue, green, red and one that is not used.
    pixels[0::3], pixels[1::3], pixels[2::3] = row[2::4], row[1::4], row[0::4]
    rows += b"\0" + pixels
    for x in range(width):
        if (colour := pixels[x * 3 : x * 3 + 3].hex()) in seen:
            seen[colour].append((x, y))


def chunk(name: bytes, body: bytes) -> bytes:
    return struct.pack(">I", len(body)) + name + body + struct.pack(">I", zlib.crc32(name + body))


with open(target, "wb") as file:
    file.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
    file.write(chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))
# The middle of what has each colour, since the place of a button depends on the font that the computer has.
for all_of_it in seen.values():
    print(*(sum(it[axis] for it in all_of_it) // len(all_of_it) for axis in (0, 1)))
END
picture() { python3 "$work/picture.py" "$work/screen/Xvfb_screen0" "$out/$1.png" 480 240 "${@:2}"; }

# opens KIND [START]: starts the program, and waits for its window. No other program moves it, so it is in the corner.
opens() {
  "$work/$1" "${@:2}" > "$out/$1.out" 2> "$out/$1.err" &
  app=$!
  window=$(timeout 20 xdotool search --sync --onlyvisible --name '^A counter in a window$' | head -n 1)
  xdotool mousemove 600 600
  sleep 0.5
}
# closes: asks the window to close, as its frame would. The program has to end by itself, and well.
closes() {
  xdotool windowfocus "$window" key ctrl+q
  timeout 10 tail --pid="$app" -f /dev/null || { echo "error: the program did not end" >&2; exit 1; }
  wait "$app" || { echo "error: the program failed" >&2; cat "$out/$1.err" >&2; exit 1; }
  app=
}
clicks() { # X Y TIMES
  local _
  for _ in $(seq "$3"); do
    xdotool mousemove "$1" "$2" click 1
    sleep 0.2
  done
}
for kind in guizo rust; do
  opens "$kind"
  { read -r -a more; read -r -a less; } < <(picture "$kind-0" 2563eb dc2626)
  clicks "${more[@]}" 4
  clicks "${less[@]}" 1
  xdotool mousemove 600 600
  sleep 0.5
  # The mouse is gone, so the button that it was on has its own colour again.
  [ -n "$(picture "$kind-3" dc2626)" ] || { echo "error: $kind: the button lost its colour" >&2; exit 1; }
  closes "$kind"
  [ "$(tr '\n' ' ' < "$out/$kind.out")" = "1 2 3 4 3 " ] || { echo "error: $kind: the clicks gave $(cat "$out/$kind.out")" >&2; exit 1; }
  ! cmp -s "$out/$kind-0.png" "$out/$kind-3.png" || { echo "error: $kind: the window did not change" >&2; exit 1; }
  opens "$kind" 4
  clicks "${less[@]}" 1
  xdotool mousemove 600 600
  sleep 0.5
  picture "$kind-from-4"
  closes "$kind"
  cmp "$out/$kind-3.png" "$out/$kind-from-4.png" || { echo "error: $kind: the window does not show three" >&2; exit 1; }
done
cmp "$out/guizo-3.png" "$out/rust-3.png" || { echo "error: the two programs do not show the same" >&2; exit 1; }
echo "The window counted four clicks and took one back, with both compilers"
