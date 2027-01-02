// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::cell::Cell;
use std::io::{BufReader, Cursor};
use std::rc::Rc;

use json::{decode, encode, Object, Value};

use crate::rpc::{read, read_line, write_line, Line, Message};
use crate::{Answer, Server, Tool, ToolError};

const ADD: &str = r#"{"type":"object","properties":{"a":{"type":"integer"},"b":{"type":"integer"}},"required":["a","b"],"additionalProperties":false}"#;
const NOTHING: &str = r#"{"type":"object"}"#;
const HELLO: &str = r#"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}}"#;

/// A server with a tool that adds, one that fails and one that answers with an object. The number counts the calls.
fn server() -> (Server, Rc<Cell<u32>>) {
    let calls = Rc::new(Cell::new(0));
    let counted = calls.clone();
    let server = Server::new("sums", "1.2")
        .instructions("Adds small numbers.")
        .tool(Tool::new("add", "The sum of two numbers", ADD).unwrap().only_reads(), move |given| {
            counted.set(counted.get() + 1);
            let number = |name: &str| given.get(name).and_then(Value::as_f64).ok_or("no number");
            Ok(Answer::Text((number("a")? + number("b")?).to_string()))
        })
        .unwrap()
        .tool(Tool::new("fail", "Fails", NOTHING).unwrap(), |_| Err("the disk is\nfull".to_string()))
        .unwrap()
        .tool(Tool::new("size", "A size", NOTHING).unwrap(), |_| {
            let mut size = Object::new();
            size.push(("bytes".to_string(), Value::Number(3.0)));
            Ok(Answer::Object(size))
        })
        .unwrap();
    (server, calls)
}

/// What the server answers to these lines, line by line.
fn talk(lines: &str) -> Vec<String> {
    let mut out = Vec::new();
    server().0.run(Cursor::new(lines.as_bytes().to_vec()), &mut out).unwrap();
    String::from_utf8(out).unwrap().lines().map(str::to_string).collect()
}

/// The answer to one message after the talk began.
fn ask(message: &str) -> String {
    talk(&format!("{HELLO}\n{message}\n")).get(1).cloned().unwrap_or_default()
}

fn error(id: &str, code: i32, why: &str) -> String {
    format!(r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":{}}}}}"#, encode(&Value::String(why.to_string())))
}

#[test]
fn a_whole_talk_goes_as_the_protocol_says() {
    let said = talk(&format!(
        "{HELLO}\r\n{}\n\n{}\n{}\n{}",
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":"two","method":"tools/call","params":{"name":"add","arguments":{"a":2,"b":40}}}"#,
        // The last line has no end.
        r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#,
    ));
    assert_eq!(said.len(), 4, "{said:?}");
    assert_eq!(
        said[0],
        r#"{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{"listChanged":false}},"serverInfo":{"name":"sums","version":"1.2"},"instructions":"Adds small numbers."}}"#
    );
    let listed = decode(&said[1]).unwrap();
    let Some(Value::Array(tools)) = listed.get("result").and_then(|it| it.get("tools")) else { panic!("{}", said[1]) };
    let names: Vec<_> = tools.iter().map(|it| it.get("name").and_then(Value::as_str).unwrap()).collect();
    assert_eq!(names, ["add", "fail", "size"]);
    assert_eq!(tools[0].get("inputSchema"), Some(&decode(ADD).unwrap()));
    assert_eq!(tools[0].get("annotations").and_then(|it| it.get("readOnlyHint")), Some(&Value::Bool(true)));
    assert_eq!(tools[1].get("annotations").and_then(|it| it.get("readOnlyHint")), Some(&Value::Bool(false)));
    assert_eq!(said[2], r#"{"jsonrpc":"2.0","id":"two","result":{"content":[{"type":"text","text":"42"}],"isError":false}}"#);
    assert_eq!(said[3], r#"{"jsonrpc":"2.0","id":3,"result":{}}"#);
}

#[test]
fn a_version_that_is_not_spoken_gets_the_newest() {
    for (asked, given) in [("2025-11-25", "2025-11-25"), ("2025-06-18", "2025-06-18"), ("2024-11-05", "2025-11-25"), ("2099-01-01", "2025-11-25")] {
        let said = talk(&HELLO.replace("2025-06-18", asked));
        assert!(said[0].contains(&format!(r#""protocolVersion":"{given}""#)), "{asked}: {}", said[0]);
    }
}

#[test]
fn nothing_but_a_ping_comes_before_the_start_and_the_start_comes_once() {
    let said = talk(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\n{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"initialize\"}\n",
    );
    assert_eq!(
        said,
        [error("1", -32600, "`initialize` comes first"), r#"{"jsonrpc":"2.0","id":2,"result":{}}"#.to_string(), error("3", -32602, "`protocolVersion` is missing")]
    );
    assert_eq!(ask(HELLO), error("0", -32600, "`initialize` comes once"));
}

#[test]
fn a_tool_is_called_only_with_what_fits_its_schema() {
    let (mut server, calls) = server();
    server.answer(HELLO.as_bytes()).unwrap();
    for (given, wrong) in [
        (r#""arguments":{"a":1}"#, true),
        (r#""arguments":{"a":1,"b":"2"}"#, true),
        (r#""arguments":{"a":1,"b":2.5}"#, true),
        (r#""arguments":{"a":1,"b":2,"c":3}"#, true),
        (r#""arguments":[1,2]"#, true),
        (r#""arguments":null"#, true),
        (r#""x":1"#, true),
        (r#""arguments":{"a":1,"b":2}"#, false),
    ] {
        let before = calls.get();
        let message = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"add",{given}}}}}"#);
        let said = server.answer(message.as_bytes()).unwrap();
        let result = said.get("result").unwrap();
        assert_eq!(result.get("isError"), Some(&Value::Bool(wrong)), "{given}");
        assert_eq!(calls.get() - before, u32::from(!wrong), "{given}");
        let Some(Value::Array(content)) = result.get("content") else { panic!("{given}") };
        assert!(!content[0].get("text").and_then(Value::as_str).unwrap().is_empty(), "{given}");
    }
}

#[test]
fn a_call_that_fails_is_an_answer_and_an_object_comes_twice() {
    let call = |name: &str| ask(&format!(r#"{{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{{"name":"{name}"}}}}"#));
    assert_eq!(call("fail"), r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"the disk is\nfull"}],"isError":true}}"#);
    assert_eq!(
        call("size"),
        r#"{"jsonrpc":"2.0","id":1,"result":{"content":[{"type":"text","text":"{\"bytes\":3}"}],"structuredContent":{"bytes":3},"isError":false}}"#
    );
    assert_eq!(call("other"), error("1", -32602, "there is no tool \"other\""));
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/call"}"#), error("1", -32602, "`name` is missing"));
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"cursor":"x"}}"#), error("1", -32602, "there is no such page"));
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":1,"method":"resources/list"}"#), error("1", -32601, "there is no method \"resources/list\""));
}

#[test]
fn a_broken_message_is_answered_and_the_talk_goes_on() {
    let id = "`id` has to be a string or a whole number below 2^53";
    for (message, id, code, why) in [
        ("[]", "null", -32600, "several messages at once are not taken"),
        ("1", "null", -32600, "a message is an object"),
        (r#"{"id":1,"method":"ping"}"#, "1", -32600, "`jsonrpc` has to be \"2.0\""),
        (r#"{"jsonrpc":"1.0","id":"x","method":"ping"}"#, "\"x\"", -32600, "`jsonrpc` has to be \"2.0\""),
        (r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#, "null", -32600, id),
        (r#"{"jsonrpc":"2.0","id":1.5,"method":"ping"}"#, "null", -32600, id),
        (r#"{"jsonrpc":"2.0","id":9007199254740993,"method":"ping"}"#, "null", -32600, id),
        (r#"{"jsonrpc":"2.0","id":{},"method":"ping"}"#, "null", -32600, id),
        (r#"{"jsonrpc":"2.0","id":1,"method":2}"#, "1", -32600, "`method` has to be a string"),
        (r#"{"jsonrpc":"2.0","id":1}"#, "1", -32600, "there is no `method`"),
        (r#"{"jsonrpc":"2.0"}"#, "null", -32600, "there is no `method`"),
        (r#"{"jsonrpc":"2.0","id":1,"method":"ping","params":3}"#, "1", -32600, "`params` has to be an object or a list"),
    ] {
        let said = talk(&format!("{message}\n{HELLO}\n"));
        assert_eq!(said.len(), 2, "{message}");
        assert_eq!(said[0], error(id, code, why), "{message}");
    }
    for message in ["{", "nothing", "{\"a\":1,\"a\":2}", &"[".repeat(100_000)] {
        assert!(ask(message).starts_with(r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"#), "{}", ask(message));
    }
    assert_eq!(server().0.answer(b"\"\xff\"").unwrap().get("error").and_then(|it| it.get("code")), Some(&Value::Number(-32700.0)));
    // The largest number that stays exact is written as it came.
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":9007199254740991,"method":"ping"}"#), r#"{"jsonrpc":"2.0","id":9007199254740991,"result":{}}"#);
    assert_eq!(ask(r#"{"jsonrpc":"2.0","id":-7,"method":"ping"}"#), r#"{"jsonrpc":"2.0","id":-7,"result":{}}"#);
}

#[test]
fn what_wants_no_answer_gets_none() {
    for message in [
        r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":1}}"#,
        r#"{"jsonrpc":"2.0","method":"no such thing"}"#,
        r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"add"}}"#,
        r#"{"jsonrpc":"2.0","id":5,"result":{}}"#,
        r#"{"jsonrpc":"2.0","id":5,"error":{"code":1,"message":"x"}}"#,
        r#"{"jsonrpc":"2.0","id":null,"error":{"code":1,"message":"x"}}"#,
    ] {
        assert_eq!(ask(message), "", "{message}");
    }
    let answer = read(br#"{"jsonrpc":"2.0","id":5,"result":7}"#).unwrap();
    assert_eq!(answer, Message::Answer { id: Value::Number(5.0), result: Ok(Value::Number(7.0)) });
}

#[test]
fn a_line_over_the_limit_is_passed_over_and_not_kept() {
    let ping = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    let mut out = Vec::new();
    let input = format!("{}\n{ping}\n{}", "x".repeat(1_000_000), "y".repeat(500));
    server().0.longest_line(ping.len()).run(BufReader::with_capacity(16, Cursor::new(input.into_bytes())), &mut out).unwrap();
    let long = error("null", -32600, "a message has 40 bytes at most");
    assert_eq!(String::from_utf8(out).unwrap(), format!("{long}\n{}\n{long}\n", r#"{"jsonrpc":"2.0","id":1,"result":{}}"#));

    let mut input = Cursor::new(b"abc\n\n \r\nabcd\nabc".to_vec());
    let mut next = || read_line(&mut input, 3).unwrap();
    assert_eq!(next(), Some(Line::Text(b"abc".to_vec())));
    assert_eq!(next(), Some(Line::TooLong));
    assert_eq!(next(), Some(Line::Text(b"abc".to_vec())));
    assert_eq!(next(), None);
    let mut out = Vec::new();
    write_line(&mut out, &Value::String("a\nb\u{2028}".to_string())).unwrap();
    assert_eq!(out.iter().filter(|&&byte| byte == b'\n').count(), 1);
}

#[test]
fn a_tool_that_makes_no_sense_is_not_added() {
    for name in ["", "a b", "é", "a/b", &"x".repeat(129)] {
        assert_eq!(Tool::new(name, "", NOTHING).unwrap_err(), ToolError::Name(name.to_string()));
    }
    for schema in ["", "{", "[]", "{}", r#"{"type":"string"}"#, r#"{"type":"object","no such keyword":1}"#] {
        assert!(matches!(Tool::new("a", "", schema), Err(ToolError::Schema(_))), "{schema}");
    }
    let twice = server().0.tool(Tool::new("add", "", NOTHING).unwrap(), |_| Ok("".into()));
    assert_eq!(twice.err(), Some(ToolError::Twice("add".to_string())));
}

#[test]
fn a_changed_message_never_ends_the_program() {
    let message = br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"add","arguments":{"a":1,"b":2}}}"#;
    let (mut server, _) = server();
    server.answer(HELLO.as_bytes()).unwrap();
    for place in 0..message.len() {
        let _ = server.answer(&message[..place]);
        for with in b"\0 \"{}[]:,0-e.x\\\xff" {
            let mut changed = message.to_vec();
            changed[place] = *with;
            let answer = server.answer(&changed);
            assert!(answer.is_none_or(|it| it.get("jsonrpc").is_some()));
        }
    }
}
