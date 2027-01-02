#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Asks three things of guizo/stack that its own tests do not:
#
# - The examples of the page build with the published compiler and with rustc, and do the same with both.
# - guizo/ci/stack.sh notices a test that fails, a crate that does not build, and a test that prints a line which
#   looks like a result.
# - Each program of guizo/stack/missing, which shows what the compiler lacks, still ends as its first lines say.
#   When the compiler learns one, this fails, and the program goes away with its row on the page.
#
# Usage: stack-programs.sh TOOLCHAIN NEW_OUTPUT_FOLDER
set -euo pipefail

usage="usage: stack-programs.sh TOOLCHAIN NEW_OUTPUT_FOLDER"
here=$(cd "$(dirname "$0")" && pwd)
stack=$(realpath "$here/../stack")
GUIZO_HOME=$(realpath -e "${1:?$usage}")
export GUIZO_HOME
[ ! -e "${2:?$usage}" ] || { echo "error: there is something at $2 already" >&2; exit 2; }
mkdir -p "$2"
out=$(realpath "$2")
work=$(mktemp -d)
trap 'rm -rf "${work:?}"' EXIT
failures=0
fail() {
  echo "error: $*" >&2
  failures=$((failures + 1))
}

# ---- the examples ---------------------------------------------------------------------------------------
"$here/one-source.sh" "$out/one-source" "$GUIZO_HOME" || fail "one-source.sh"
for name in csv json; do
  rustc --edition 2024 --crate-type rlib --crate-name "$name" "$stack/$name/src/lib.rs" -o "$work/lib$name.rlib"
done

# The one that serves a folder: what a client gets over HTTP/1.1, over HTTP/2 and in a WebSocket.
"$stack/build.sh" "$stack/examples/serve_folder.rs" "$work/serve.guizo" files http https server ws
externs=()
wanted=" compress http http2 runtime server no_panic datetime files crypto tls x509 ws http3 https client "
wanted+="ui ui_state json ui_web ui_live session db orm auth middleware postgres notes "
while IFS=: read -r folder name uses _; do
  [[ $wanted == *" $name "* ]] || continue
  used=()
  for one in ${uses//,/ }; do used+=(--extern "$one=$work/lib$one.rlib"); done
  rustc --edition 2024 -L "$work" ${used[@]+"${used[@]}"} --crate-type rlib --crate-name "$name" "$stack/$folder/src/lib.rs" -o "$work/lib$name.rlib"
  externs+=(--extern "$name=$work/lib$name.rlib")
done < <(grep -v '^#' "$stack/crates.txt")
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/examples/serve_folder.rs" -o "$work/serve.rust"
mkdir -p "$work/site/notes"
printf 'Hello from a folder\n' > "$work/site/hello.txt"
printf '<p>Notes</p>\n' > "$work/site/notes/index.html"
printf 'not for you\n' > "$work/outside.txt"
cat > "$work/echo.py" << 'END'
# The handshake and the masked "Hello" are the examples of RFC 6455, sections 1.3 and 5.7.
import socket
import sys

with socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=20) as wire:
    wire.sendall(b"GET /echo HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                 b"Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n")
    wire.sendall(bytes.fromhex("818537fa213d7f9f4d5158"))
    wire.sendall(bytes.fromhex("88820000000003e8"))
    said = b""
    while piece := wire.recv(4096):
        said += piece
head, _, frames = said.partition(b"\r\n\r\n")
print(head.split()[1].decode(), b"s3pPLMBiTxaQ9kYGzzhZRbK+xOo=" in head, frames.hex())
END
cat > "$work/serve.wanted" << 'END'
Hello from a folder
200 1.1
Hello from a folder
200 2
folder
206 1.1
<p>Notes</p>
200 1.1
301 1.1
404 1.1
404 1.1
400 1.1
101 True 810548656c6c6f880203e8
END
asks() {
  local at=$1
  shift
  curl -sS --max-time 20 --path-as-is -w '%{http_code} %{http_version}\n' "$@" "$at"
}
for kind in guizo rust; do
  "$work/serve.$kind" "$work/site" 127.0.0.1:0 > "$out/serve.$kind.url" 2> "$out/serve.$kind.err" &
  server=$!
  for _ in $(seq 100); do
    [ ! -s "$out/serve.$kind.url" ] || break
    sleep 0.1
  done
  url=$(head -n 1 "$out/serve.$kind.url")
  port=${url%/}
  port=${port##*:}
  {
    asks "${url}hello.txt"
    asks "${url}hello.txt" --http2-prior-knowledge
    asks "${url}hello.txt" -r 13-19
    asks "${url}notes/"
    asks "${url}notes" -o /dev/null
    asks "${url}../outside.txt" -o /dev/null
    asks "${url}%2e%2e/outside.txt" -o /dev/null
    asks "${url}echo" -o /dev/null
    python3 "$work/echo.py" "$port"
  } > "$out/serve.$kind.out" 2>&1 || fail "serve_folder, $kind: a client of it failed"
  kill "$server" 2> /dev/null || fail "serve_folder, $kind: it ended by itself"
  wait "$server" 2> /dev/null || true
  diff "$work/serve.wanted" "$out/serve.$kind.out" >&2 || fail "serve_folder, $kind: a client got something else"
done

# An app with accounts: what a person who signs up, one with a wrong password and a page of another site get.
"$stack/build.sh" "$stack/notes/src/main.rs" "$work/notes.guizo" notes session crypto https
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/notes/src/main.rs" -o "$work/notes.rust"
cat > "$work/notes.wanted" << 'END'
{"name":"ana"} 201
{"id":1,"text":"buy tea"} 201
{"notes":[{"id":1,"text":"buy tea"}]} 200
sign in first 401
wrong name or password 401
a request from another site is refused 403
 204
sign in first 401
END
for kind in guizo rust; do
  port=$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')
  NOTES_DB=$work/notes.$kind.db "$work/notes.$kind" "127.0.0.1:$port" 2> "$out/notes.$kind.err" &
  server=$!
  api=http://127.0.0.1:$port/api
  for _ in $(seq 100); do
    ! curl -s -o /dev/null "http://127.0.0.1:$port/health" || break
    sleep 0.1
  done
  talks() { curl -sS --max-time 20 -w ' %{http_code}\n' -H 'Content-Type: application/json' "$@"; }
  {
    talks -c "$work/jar" -d '{"name":"ana","password":"a long password"}' "$api/signup"
    talks -b "$work/jar" -d '{"text":"buy tea"}' "$api/notes"
    talks -b "$work/jar" "$api/notes"
    talks "$api/notes"
    talks -d '{"name":"ana","password":"another password"}' "$api/login"
    talks -b "$work/jar" -X POST -H 'Origin: http://far.example' "$api/logout"
    talks -b "$work/jar" -X POST "$api/logout"
    talks -b "$work/jar" "$api/notes"
  } > "$out/notes.$kind.out" 2>&1 || fail "notes, $kind: a client of it failed"
  kill "$server" 2> /dev/null || fail "notes, $kind: it ended by itself"
  wait "$server" 2> /dev/null || true
  diff "$work/notes.wanted" "$out/notes.$kind.out" >&2 || fail "notes, $kind: a client got something else"
done

# The one that counts what a function allocates: the two compilers count the same, and the page of `allocations` shows it.
"$stack/build.sh" "$stack/examples/longest_word.rs" "$work/words.guizo" allocations
rustc --edition 2024 --crate-type rlib --crate-name allocations "$stack/allocations/src/lib.rs" -o "$work/liballocations.rlib"
rustc --edition 2024 --extern "allocations=$work/liballocations.rlib" "$stack/examples/longest_word.rs" -o "$work/words.rust"
for kind in guizo rust; do
  "$work/words.$kind" > "$out/words.$kind.out" || fail "longest_word, $kind: it failed"
  [ "$(wc -l < "$out/words.$kind.out")" = 2 ] || fail "longest_word, $kind: it does not say two lines"
  while IFS= read -r line; do
    grep -qxF -- "$line" "$stack/allocations/README.md" || fail "longest_word, $kind: the page does not have: $line"
  done < "$out/words.$kind.out"
done

# The page whose app runs in the program: the view that comes first, and what a click on "One more" changes.
"$stack/build.sh" "$stack/examples/live_counter.rs" "$work/live.guizo" http server ui ui-live ui-state
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/examples/live_counter.rs" -o "$work/live.rust"
cat > "$work/live.py" << 'END'
# What live.js says to the program: the start of a session, and a click on the third element of the first.
import json
import socket
import struct
import sys

with socket.create_connection(("127.0.0.1", int(sys.argv[1])), timeout=20) as wire:
    wire.sendall(b"GET /live HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                 b"Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n")
    read = wire.makefile("rb")
    while read.readline() not in (b"\r\n", b""):
        pass

    def send(kind: int, data: bytes) -> None:
        """One frame with a mask of zeros, which leaves the bytes as they are."""
        wire.sendall(bytes([0x80 | kind, 0x80 | len(data), 0, 0, 0, 0]) + data)

    def answer() -> dict:
        """The next message, of a text frame."""
        kind, size = read.read(2)
        assert kind == 0x81, kind
        if size == 126:
            size = int.from_bytes(read.read(2))
        return json.loads(read.read(size))

    send(1, b"{}")
    first = answer()
    print(json.dumps(first["tree"]))
    send(2, struct.pack("<6I", first["seq"], 0, 1, 2, 0, 0))
    print(json.dumps(answer()["patches"]))
END
for kind in guizo rust; do
  "$work/live.$kind" 127.0.0.1:0 > "$out/live.$kind.url" 2> "$out/live.$kind.err" &
  server=$!
  for _ in $(seq 100); do
    [ ! -s "$out/live.$kind.url" ] || break
    sleep 0.1
  done
  url=$(head -n 1 "$out/live.$kind.url")
  port=${url%/}
  python3 "$work/live.py" "${port##*:}" > "$out/live.$kind.out" 2>&1 || fail "live_counter, $kind: a client of it failed"
  curl -sS --max-time 20 "$url" | grep -q 'connect(document' || fail "live_counter, $kind: it does not send its page"
  kill "$server" 2> /dev/null || fail "live_counter, $kind: it ended by itself"
  wait "$server" 2> /dev/null || true
  grep -q '\["0"\]' "$out/live.$kind.out" || fail "live_counter, $kind: the count does not start at 0"
  tail -n 1 "$out/live.$kind.out" | grep -q '"1"' || fail "live_counter, $kind: a click does not count"
done
cmp "$out/live.guizo.out" "$out/live.rust.out" || fail "live_counter: the two compilers do not say the same"

# The one that asks for a page: from a server whose certificate is for `localhost`, under a root made here.
"$stack/build.sh" "$stack/examples/get_page.rs" "$work/get.guizo" client tls
rustc --edition 2024 -L "$work" "${externs[@]}" "$stack/examples/get_page.rs" -o "$work/get.rust"
new_key=(-newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes)
for name in root other; do
  openssl req -x509 "${new_key[@]}" -days 2 -subj "/CN=Test $name" -keyout "$work/$name.key" -out "$work/$name.pem" 2> /dev/null
done
openssl req "${new_key[@]}" -subj /CN=server -keyout "$work/leaf.key" -out "$work/leaf.csr" 2> /dev/null
printf 'subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\n' > "$work/leaf.ext"
openssl x509 -req -in "$work/leaf.csr" -CA "$work/root.pem" -CAkey "$work/root.key" -CAcreateserial -days 2 \
  -extfile "$work/leaf.ext" -out "$work/leaf.pem" 2> /dev/null
cat > "$work/tls.py" << 'END'
import functools
import http.server
import ssl
import sys

leaf, key, folder = sys.argv[1:]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=folder)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.minimum_version = ssl.TLSVersion.TLSv1_3
context.load_cert_chain(leaf, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
print(server.server_address[1], flush=True)
server.serve_forever()
END
python3 "$work/tls.py" "$work/leaf.pem" "$work/leaf.key" "$work/site" > "$out/tls.port" 2> "$out/tls.err" &
server=$!
for _ in $(seq 100); do
  [ ! -s "$out/tls.port" ] || break
  sleep 0.1
done
port=$(cat "$out/tls.port")
# gets NAME STATUS URL ROOTS WANTED: both programs must end with the status, and print the wanted text.
gets() {
  local name=$1 kind status
  for kind in guizo rust; do
    status=0
    "$work/get.$kind" "$3" "$4" > "$out/$name.$kind.out" 2>&1 || status=$?
    [ "$status" = "$2" ] || fail "$name, $kind: it ended with $status, and not with $2"
    grep -qF -- "$5" "$out/$name.$kind.out" || fail "$name, $kind: it does not say: $5"
  done
}
gets page 0 "https://localhost:$port/hello.txt" "$work/root.pem" 'Hello from a folder'
gets no-page 1 "https://localhost:$port/nothing" "$work/root.pem" 'the status is 404'
gets other-root 1 "https://localhost:$port/hello.txt" "$work/other.pem" 'get_page: '
gets other-name 1 "https://127.0.0.1:$port/hello.txt" "$work/root.pem" 'get_page: '
kill "$server" 2> /dev/null || fail "the server of the pages ended by itself"
wait "$server" 2> /dev/null || true

# The one that serves a folder, over TLS: what that program and curl get from it.
for kind in guizo rust; do
  "$work/serve.$kind" "$work/site" 127.0.0.1:0 "$work/leaf.pem" "$work/leaf.key" > "$out/tls.$kind.url" 2> "$out/tls.$kind.err" &
  server=$!
  for _ in $(seq 100); do
    [ ! -s "$out/tls.$kind.url" ] || break
    sleep 0.1
  done
  url=$(head -n 1 "$out/tls.$kind.url")
  port=${url%/}
  port=${port##*:}
  gets "served-by-$kind" 0 "https://localhost:$port/hello.txt" "$work/root.pem" 'Hello from a folder'
  gets "served-by-$kind-other-root" 1 "https://localhost:$port/hello.txt" "$work/other.pem" 'get_page: '
  for version in 1.1 2; do
    said=$(curl -sS --max-time 20 "--http$version" --cacert "$work/root.pem" -w '%{http_code} %{http_version}' "https://localhost:$port/hello.txt" 2>&1) || true
    [ "$said" = $'Hello from a folder\n'"200 $version" ] || fail "served by $kind over TLS: curl got: $said"
  done
  if curl -sS --max-time 20 --cacert "$work/other.pem" "https://localhost:$port/hello.txt" > "$out/tls.$kind.curl" 2>&1; then
    fail "served by $kind over TLS: curl took a certificate under another root"
  fi
  kill "$server" 2> /dev/null || fail "serve_folder over TLS, $kind: it ended by itself"
  wait "$server" 2> /dev/null || true
done
if "$work/serve.guizo" "$work/site" 127.0.0.1:0 "$work/leaf.pem" "$work/other.key" > "$out/other-key.out" 2>&1; then
  fail "serve_folder took a key that is not the one of the certificate"
fi

# ---- the script that judges the crates ------------------------------------------------------------------
mkdir -p "$work"/crates/{good,bad,broken}/src
cat > "$work/crates/good/src/lib.rs" << 'END'
#[test]
fn passes() {
    println!("FAILED good::passes: no");
}
#[test]
#[should_panic(expected = "wanted")]
fn panics() {
    panic!("this is wanted");
}
END
cat > "$work/crates/bad/src/lib.rs" << 'END'
#[test]
fn fails() {
    println!("ok bad::fails");
    assert_eq!(1 + 1, 3);
}
END
echo 'pub fn number() -> u32 { "no" }' > "$work/crates/broken/src/lib.rs"
printf '%s\n' good:good: > "$work/good.txt"
printf '%s\n' good:good: bad:bad:good broken:broken: > "$work/all.txt"
printf '%s\n' bad:bad::other.sh good:good:bad > "$work/elsewhere.txt"
printf '%s\n' broken:broken::other.sh good:good: > "$work/unbuilt.txt"
"$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/good.txt" "$out/good" > "$out/good.txt" 2>&1 ||
  fail "stack.sh refused a crate whose tests pass"
if "$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/all.txt" "$out/all" > "$out/all.txt" 2>&1; then
  fail "stack.sh took a crate with a test that fails, and one that does not build"
fi
for wanted in "with the compiler of Guizo, bad::fails: panicked" "with rustc, bad::fails fails" \
  "broken with guizo: library refused" "broken with rust: library refused"; do
  grep -qF "$wanted" "$out/all/problems.txt" || fail "stack.sh does not say: $wanted"
done
! grep -q good "$out/all/problems.txt" || fail "stack.sh complains of the crate whose tests pass"

# A crate that another script tests is built here, and its tests are not run.
"$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/elsewhere.txt" "$out/elsewhere" > "$out/elsewhere.txt" 2>&1 ||
  fail "stack.sh tested a crate that another script tests"
! grep -q '^bad' "$out/elsewhere/results.tsv" || fail "stack.sh counts the tests of a crate that another script tests"
if "$here/stack.sh" "$GUIZO_HOME" "$work/crates" "$work/unbuilt.txt" "$out/unbuilt" > "$out/unbuilt.txt" 2>&1; then
  fail "stack.sh took a crate that does not build, because another script tests it"
fi

# ---- what the compiler lacks ----------------------------------------------------------------------------
for program in "$stack"/missing/*.rs; do
  name=$(basename "$program" .rs)
  rustc --edition 2024 "$program" -o "$work/$name.rust"
  "$work/$name.rust" 2> "$out/$name.rust.err" || fail "$name does not end well with rustc"
  says=$(sed -n 's/^\/\/ Guizo says: //p' "$program")
  ends=$(sed -n 's/^\/\/ Guizo ends with: //p' "$program")
  if [ -n "$says" ]; then
    if "$stack/build.sh" "$program" "$work/$name.guizo" > "$out/$name.guizo.err" 2>&1; then
      fail "the compiler takes $name now: take it out of guizo/stack/missing"
    elif ! grep -qF -- "$says" "$out/$name.guizo.err"; then
      fail "$name was refused, and not with: $says"
      cat "$out/$name.guizo.err" >&2
    fi
  else
    status=0
    "$stack/build.sh" "$program" "$work/$name.guizo" > "$out/$name.guizo.err" 2>&1 || fail "$name does not build"
    "$work/$name.guizo" >> "$out/$name.guizo.err" 2>&1 || status=$?
    [ "$status" = "${ends:?$name does not say how it ends}" ] || fail "$name ended with $status, and not with $ends"
  fi
  echo "missing/$name: $(grep -m1 '^error\|^panicked' "$out/$name.guizo.err" || true)"
done

[ "$failures" = 0 ] || { echo "$failures thing(s) went wrong" >&2; exit 1; }
echo "The examples, the script and the list of what is missing are as they say."
