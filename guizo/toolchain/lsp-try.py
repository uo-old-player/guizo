#!/usr/bin/env python3
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Speaks with `guizo lsp` as an editor does, and checks what it answers.

try.sh runs it on the installed toolchain: the server starts, a file with a mistake is opened, the mistake comes back
as a diagnostic, hover shows the declaration of a function, and the server ends when it is told to.

Usage: lsp-try.py GUIZO FOLDER
GUIZO is the command of the toolchain, and FOLDER a program that `guizo check` takes, such as one of `guizo new`.
"""

import json
import pathlib
import queue
import subprocess
import sys
import threading
import time

# The longest that any one answer may take.
PATIENCE = 180


def main() -> int:
    guizo, folder = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
    source = folder / "src/main.rt"
    text = source.read_text(encoding="utf-8")
    mistake = text + "\nfn a_mistake() -> u32 {\n    true\n}\n"
    server = subprocess.Popen([guizo, "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, cwd=folder)
    said: queue.Queue = queue.Queue()

    def listen() -> None:
        while True:
            length = None
            while True:
                line = server.stdout.readline()
                if not line:
                    said.put(None)
                    return
                if line == b"\r\n":
                    break
                name, _, value = line.partition(b":")
                if name.lower() == b"content-length":
                    length = int(value)
            said.put(json.loads(server.stdout.read(length)))

    threading.Thread(target=listen, daemon=True).start()

    def send(method: str, params: object, number: int | None = None) -> None:
        message = {"jsonrpc": "2.0", "method": method, "params": params}
        if number is not None:
            message["id"] = number
        body = json.dumps(message).encode("utf-8")
        server.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
        server.stdin.flush()

    def wait(what: str, wanted) -> dict:
        end = time.monotonic() + PATIENCE
        while True:
            try:
                message = said.get(timeout=max(end - time.monotonic(), 0.1))
            except queue.Empty:
                raise SystemExit(f"error: no {what} in {PATIENCE} seconds")
            if message is None:
                raise SystemExit(f"error: the server ended before the {what}")
            if wanted(message):
                print(f"{what}: {json.dumps(message)[:400]}")
                return message

    try:
        uri = source.as_uri()
        send("initialize", {"processId": None, "rootUri": folder.as_uri(), "capabilities": {}}, 1)
        offered = wait("answer to initialize", lambda it: it.get("id") == 1)["result"]["capabilities"]
        assert offered["hoverProvider"], "the server offers no hover"
        send("initialized", {})
        send("textDocument/didOpen", {"textDocument": {"uri": uri, "languageId": "rattle", "version": 1, "text": mistake}})
        found = wait("diagnostics", lambda it: it.get("method") == "textDocument/publishDiagnostics" and it["params"]["diagnostics"])
        assert found["params"]["uri"].endswith("/src/main.rt"), "the diagnostics are of another file"
        line = mistake[: mistake.index("    true\n")].count("\n")
        lines = [it["range"]["start"]["line"] for it in found["params"]["diagnostics"]]
        assert line in lines, f"the mistake is on line {line}, and the diagnostics are on {lines}"
        at = mistake.index("a_mistake")
        position = {"line": mistake[:at].count("\n"), "character": at - mistake.rfind("\n", 0, at) - 1}
        send("textDocument/hover", {"textDocument": {"uri": uri}, "position": position}, 2)
        hover = wait("answer to hover", lambda it: it.get("id") == 2)["result"]
        assert hover and "a_mistake" in json.dumps(hover), "hover does not show the function"
        send("shutdown", None, 3)
        wait("answer to shutdown", lambda it: it.get("id") == 3)
        send("exit", None)
        status = server.wait(timeout=PATIENCE)
        assert status == 0, f"the server ended with {status}"
        assert source.read_text(encoding="utf-8") == text, "the file on the disk was changed"
    finally:
        if server.poll() is None:
            server.kill()
    print("the language server answered as an editor needs")
    return 0


if __name__ == "__main__":
    sys.exit(main())
