# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Plays the agent for examples/notes.rs: starts it, and speaks with it over its standard input and output.

Usage: python3 talk.py PROGRAM
"""

import json
import subprocess
import sys
from typing import Any


class Agent:
    def __init__(self, program: str) -> None:
        self.child = subprocess.Popen([program], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.last = 0

    def send(self, line: bytes) -> None:
        self.child.stdin.write(line + b"\n")
        self.child.stdin.flush()

    def hear(self) -> dict[str, Any]:
        line = self.child.stdout.readline()
        assert line.endswith(b"\n"), "the server said nothing"
        return json.loads(line)

    def ask(self, method: str, **params: Any) -> dict[str, Any]:
        self.last += 1
        self.send(json.dumps({"jsonrpc": "2.0", "id": self.last, "method": method, "params": params}).encode())
        answer = self.hear()
        assert answer["jsonrpc"] == "2.0" and answer["id"] == self.last, answer
        return answer

    def call(self, name: str, **arguments: Any) -> tuple[bool, str]:
        result = self.ask("tools/call", name=name, arguments=arguments)["result"]
        return result["isError"], result["content"][0]["text"]


def main() -> int:
    agent = Agent(sys.argv[1])
    info = {"name": "talk.py", "version": "1"}
    begun = agent.ask("initialize", protocolVersion="2025-11-25", capabilities={}, clientInfo=info)["result"]
    assert begun["protocolVersion"] == "2025-11-25" and begun["serverInfo"] == {"name": "notes", "version": "1.0"}
    agent.send(b'{"jsonrpc":"2.0","method":"notifications/initialized"}')
    tools = agent.ask("tools/list")["result"]["tools"]
    assert [it["name"] for it in tools] == ["add_note", "find_notes"]
    assert all(it["inputSchema"]["type"] == "object" for it in tools)
    odd = "café \U0001f600 \"quoted\" \\ and \u2028 a line end\n"
    assert agent.call("add_note", text=odd) == (False, "kept as note 1")
    assert agent.call("add_note", text="buy milk") == (False, "kept as note 2")
    assert agent.call("find_notes", word="milk") == (False, "buy milk")
    assert agent.call("find_notes", word="caf") == (False, odd)
    failed, why = agent.call("add_note", text=5)
    assert failed and "text" in why, why
    assert agent.ask("tools/call", name="rm")["error"]["code"] == -32602
    assert agent.ask("nothing")["error"]["code"] == -32601
    agent.send(b"this is no JSON")
    assert agent.hear()["error"]["code"] == -32700
    agent.send(b"x" * (5 << 20))
    assert agent.hear()["error"]["code"] == -32600
    # A thousand calls that do not wait for an answer.
    for number in range(1000, 2000):
        agent.send(json.dumps({"jsonrpc": "2.0", "id": number, "method": "tools/call", "params": {"name": "find_notes", "arguments": {"word": "milk"}}}).encode())
    assert [agent.hear()["id"] for _ in range(1000)] == list(range(1000, 2000))
    agent.child.stdin.close()
    assert agent.child.wait(10) == 0 and agent.child.stdout.read() == b""
    print("the whole talk went as it should")
    return 0


if __name__ == "__main__":
    sys.exit(main())
