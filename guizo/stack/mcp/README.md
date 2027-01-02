# Tools for agents, over MCP

A program that uses `mcp` gives tools to an AI agent: functions that the model can call. The agent starts the program, and the two speak the Model Context Protocol, versions 2025-06-18 and 2025-11-25, over standard input and output. Tested, not proved.

```rust
use json::Value;
use mcp::{Answer, Server, Tool};

let schema = r#"{"type": "object", "properties": {"word": {"type": "string"}}, "required": ["word"]}"#;
let count = Tool::new("count_letters", "How many letters a word has", schema)?.only_reads();
Server::new("letters", "1.0")
    .tool(count, |given| {
        let word = given.get("word").and_then(Value::as_str).ok_or("no word")?;
        Ok(Answer::Text(word.chars().count().to_string()))
    })?
    .serve()?;
```

[examples/notes.rs](examples/notes.rs) is a whole server, with a tool that keeps a note and one that finds it:

```sh
guizo/stack/build.sh guizo/stack/mcp/examples/notes.rs notes mcp json
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"add_note","arguments":{"text":"buy milk"}}}' | ./notes
```

```text
{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2025-11-25","capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"notes","version":"1.0"}}}
{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"kept as note 1"}],"isError":false}}
```

Many agents take the program in a file of settings such as this one:

```json
{"mcpServers": {"notes": {"command": "/path/to/notes"}}}
```

## What it promises

- **A function is called only with arguments that fit its schema.** Others are answered as a call that failed, with the place and the reason, so the model reads it and tries again. The schema is checked when the tool is added, and [`json::schema`](../json/src/schema.rs) says which words it may use.
- **An `Err` of a function goes to the model** as the answer of a call that failed. Write in it what helps, and no secret.
- **No message ends the program.** A line that is no JSON, a request without a method and a line over the limit each get an error, and the talk goes on. A line has 4 MB at most, or what `longest_line` says, and a longer one takes no more memory than that.
- **`id` comes back as it came.** A number that would not, one beyond 2^53, is refused.

A function that panics does end the program. Standard output is for the messages alone, so print with `eprintln!`.

**A tool does what the model asks, and a model can be led by what it reads.** The schema says what a call looks like, and not if it is wise. Bound what each tool can reach, and leave what can't be undone to a person. `only_reads` is a word to the agent, and nothing checks it.

## What it does not do

Only tools: no resources, no prompts, no tasks. Only standard input and output: no HTTP. One call runs at a time, to its end, so a message that cancels one comes too late. The server never asks the client for anything.

[`rpc`](src/rpc.rs) has JSON-RPC 2.0 by itself, with one message on each line, for a protocol of your own.

## How it was tested

The tests hold a whole talk in memory, line by line. [tests/talk.py](tests/talk.py) plays the agent for the example, over real pipes: it starts the program, calls the tools, sends what is broken, five megabytes on one line, and a thousand calls at once:

```sh
python3 guizo/stack/mcp/tests/talk.py ./notes
```

It passed with both compilers on 2026-12-31. No agent has used it yet.

## Where it comes from

The answers of JSON-RPC are from [`lsp`](../lsp/src/server.rs), which came from Open Rattle. A core that takes lines and opens nothing is an idea of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it was taken.
