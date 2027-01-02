// SPDX-License-Identifier: Apache-2.0
//
// `reply`, `refusal`, `object` and `string` are from Open Rattle (https://github.com/openrattleorg/rattle),
// stack/lsp/src/server.rs, commit 4f36dbef49b2921158e45ac58736b33c6f5cbd3e, under Apache-2.0. Copyright 2026 Open
// Rattle contributors. Changed and added to by the Guizo project: the rest is Copyright 2026 Caio Figueirôa.

//! JSON-RPC 2.0: what a message is, its answers, and one message on each line.

use std::io::{self, BufRead, Read, Write};

use json::{Object, Value};

pub const PARSE_ERROR: i32 = -32700;
pub const INVALID_REQUEST: i32 = -32600;
pub const UNKNOWN_METHOD: i32 = -32601;
pub const INVALID_PARAMS: i32 = -32602;
pub const INTERNAL_ERROR: i32 = -32603;

/// The largest whole number that JSON keeps exact here, since `json` holds a number as `f64`.
const LARGEST_ID: f64 = 9_007_199_254_740_991.0;

/// A message of the other side.
#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    /// It wants an answer with this `id`, a string or a whole number.
    Request { id: Value, method: String, params: Value },
    /// It wants none, whatever happens.
    Notice { method: String, params: Value },
    /// The answer to a request of this side.
    Answer { id: Value, result: Result<Value, Value> },
}

/// Reads one message. An error is the answer to send.
pub fn read(text: &[u8]) -> Result<Message, Value> {
    let refuse = |id: &Value, why: &str| Err(refusal(id, INVALID_REQUEST, why));
    let decoded = std::str::from_utf8(text).map_err(|_| "it is not UTF-8".to_string()).and_then(|text| json::decode(text).map_err(|refused| format!("{} at byte {}", refused.why, refused.at)));
    let message = match decoded {
        Ok(Value::Object(message)) => message,
        Ok(Value::Array(_)) => return refuse(&Value::Null, "several messages at once are not taken"),
        Ok(_) => return refuse(&Value::Null, "a message is an object"),
        Err(why) => return Err(refusal(&Value::Null, PARSE_ERROR, &format!("this is not JSON: {why}"))),
    };
    let id = message.get("id");
    let known = match id {
        Some(Value::String(_)) => true,
        Some(Value::Number(number)) => number.trunc() == *number && number.abs() <= LARGEST_ID,
        _ => false,
    };
    // An error names the request that it is about, if that can be told.
    let about = id.filter(|_| known).cloned().unwrap_or(Value::Null);
    if message.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return refuse(&about, "`jsonrpc` has to be \"2.0\"");
    }
    if id.is_some() && !known {
        // An error that the other side could not tie to a request has no id.
        if message.get("method").is_none() && message.get("error").is_some() {
            return Ok(Message::Answer { id: Value::Null, result: Err(message.get("error").cloned().unwrap_or(Value::Null)) });
        }
        return refuse(&Value::Null, "`id` has to be a string or a whole number below 2^53");
    }
    let Some(method) = message.get("method") else {
        return match (id, message.get("result"), message.get("error")) {
            (Some(id), Some(result), None) => Ok(Message::Answer { id: id.clone(), result: Ok(result.clone()) }),
            (Some(id), None, Some(error)) => Ok(Message::Answer { id: id.clone(), result: Err(error.clone()) }),
            _ => refuse(&about, "there is no `method`"),
        };
    };
    let Some(method) = method.as_str().map(str::to_string) else { return refuse(&about, "`method` has to be a string") };
    let params = message.get("params").cloned().unwrap_or_else(|| Value::Object(Object::new()));
    if !matches!(params, Value::Object(_) | Value::Array(_)) {
        return refuse(&about, "`params` has to be an object or a list");
    }
    Ok(match id {
        Some(id) => Message::Request { id: id.clone(), method, params },
        None => Message::Notice { method, params },
    })
}

/// The answer to a request that went well.
pub fn reply(id: &Value, result: Value) -> Value {
    object([("jsonrpc", string("2.0")), ("id", id.clone()), ("result", result)])
}

/// The answer to one that did not.
pub fn refusal(id: &Value, code: i32, why: &str) -> Value {
    let error = object([("code", Value::Number(f64::from(code))), ("message", string(why))]);
    object([("jsonrpc", string("2.0")), ("id", id.clone()), ("error", error)])
}

/// An object with these members.
pub fn object(entries: impl IntoIterator<Item = (&'static str, Value)>) -> Value {
    Value::Object(entries.into_iter().map(|(name, value)| (name.to_owned(), value)).collect())
}

pub fn string(text: &str) -> Value {
    Value::String(text.to_owned())
}

/// A line of the input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    Text(Vec<u8>),
    /// It was longer than the limit, and all of it was passed over.
    TooLong,
}

/// The next line that is not empty, without its end, or nothing at the end of the input. A line of more than `most`
/// bytes takes no more memory than that.
pub fn read_line(input: &mut impl BufRead, most: usize) -> io::Result<Option<Line>> {
    loop {
        let mut line = Vec::new();
        // One byte more, for the end of the line.
        if input.by_ref().take((most as u64).saturating_add(1)).read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        if line.last() == Some(&b'\n') {
            line.pop();
        } else if line.len() > most {
            pass_over(input)?;
            return Ok(Some(Line::TooLong));
        }
        if !line.trim_ascii().is_empty() {
            return Ok(Some(Line::Text(line)));
        }
    }
}

/// Reads up to the end of the line, and keeps nothing.
fn pass_over(input: &mut impl BufRead) -> io::Result<()> {
    loop {
        let buffer = match input.fill_buf() {
            Ok(buffer) => buffer,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        let end = buffer.iter().position(|&byte| byte == b'\n');
        let size = end.map_or(buffer.len(), |it| it + 1);
        input.consume(size);
        if end.is_some() || size == 0 {
            return Ok(());
        }
    }
}

/// Writes one message on a line of its own, and sends it at once.
pub fn write_line(output: &mut impl Write, message: &Value) -> io::Result<()> {
    // `encode` writes no line end: one in a text is `\n` there.
    let mut line = json::encode(message);
    line.push('\n');
    output.write_all(line.as_bytes())?;
    output.flush()
}
