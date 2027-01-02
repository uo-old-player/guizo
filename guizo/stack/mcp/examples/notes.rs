// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A server of two tools for an agent: `add_note` keeps a line, and `find_notes` gives those with a word in them. The
//! notes are in memory, and go when the program ends.

use std::cell::RefCell;
use std::rc::Rc;

use json::Value;
use mcp::{Answer, Server, Tool, ToolError};

fn text<'a>(given: &'a Value, name: &str) -> &'a str {
    given.get(name).and_then(Value::as_str).unwrap_or("")
}

fn server() -> Result<Server, ToolError> {
    let notes = Rc::new(RefCell::new(Vec::<String>::new()));
    let kept = notes.clone();
    let add = Tool::new(
        "add_note",
        "Keeps a note of one line",
        r#"{"type": "object", "properties": {"text": {"type": "string", "minLength": 1, "maxLength": 1000}}, "required": ["text"]}"#,
    )?;
    let find = Tool::new(
        "find_notes",
        "The notes that have a word in them, one on each line",
        r#"{"type": "object", "properties": {"word": {"type": "string"}}, "required": ["word"]}"#,
    )?;
    Server::new("notes", "1.0")
        .tool(add, move |given| {
            let mut notes = kept.borrow_mut();
            if notes.len() >= 1000 {
                return Err("there are 1,000 notes, and no more fit".to_string());
            }
            notes.push(text(given, "text").to_string());
            Ok(Answer::Text(format!("kept as note {}", notes.len())))
        })?
        .tool(find.only_reads(), move |given| {
            let notes = notes.borrow();
            let found: Vec<&str> = notes.iter().map(String::as_str).filter(|note| note.contains(text(given, "word"))).collect();
            Ok(Answer::Text(if found.is_empty() { "no note has it".to_string() } else { found.join("\n") }))
        })
}

fn main() {
    let served = server().map_err(|error| error.to_string()).and_then(|mut server| server.serve().map_err(|error| error.to_string()));
    if let Err(error) = served {
        eprintln!("notes: {error}");
        std::process::exit(1);
    }
}
