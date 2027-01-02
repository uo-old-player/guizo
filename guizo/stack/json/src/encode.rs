// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/json/src/encode.rs, commit
// a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.
// Modified by the Guizo project: this note was added, and pull request 389, by uo-old-player, changed it.

//! Writing a `Value` as compact JSON text.
//!
//! Owns: escaping and number formatting.
//! Never absorbs: reading, which is `decode.rs`.
//! A number that is not finite has no JSON form and is written as `null`,
//! as JavaScript's `JSON.stringify` does.

use crate::Value;
use std::fmt::Write;

pub fn encode(value: &Value) -> String {
    let mut out = String::new();
    write(value, &mut out);
    out
}

/// Writes `value` with line breaks and `indent` spaces, as
/// `JSON.stringify(value, null, indent)` does: empty arrays and objects
/// stay on one line, a non-empty container puts each member on its own
/// line, and a scalar keeps the text `encode` writes. Two things differ:
/// an `indent` of 0 still breaks the lines, and one above 10 is kept.
pub fn encode_pretty(value: &Value, indent: usize) -> String {
    let mut out = String::new();
    write_pretty(value, &mut out, 0, indent);
    out
}

fn indent_of(depth: usize, indent: usize, out: &mut String) {
    out.push_str(&" ".repeat(depth * indent));
}

fn write(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) if !n.is_finite() => out.push_str("null"),
        // Rust prints the shortest text that reads back to the same f64.
        Value::Number(n) => write!(out, "{n}").expect("String"),
        Value::String(s) => quote(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(item, out);
            }
            out.push(']');
        }
        Value::Object(entries) => {
            out.push('{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                quote(key, out);
                out.push(':');
                write(item, out);
            }
            out.push('}');
        }
    }
}

fn write_pretty(value: &Value, out: &mut String, depth: usize, indent: usize) {
    match value {
        Value::Array(items) if !items.is_empty() => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('\n');
                indent_of(depth + 1, indent, out);
                write_pretty(item, out, depth + 1, indent);
            }
            out.push('\n');
            indent_of(depth, indent, out);
            out.push(']');
        }
        Value::Object(entries) if !entries.is_empty() => {
            out.push('{');
            for (i, (key, item)) in entries.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push('\n');
                indent_of(depth + 1, indent, out);
                quote(key, out);
                out.push_str(": ");
                write_pretty(item, out, depth + 1, indent);
            }
            out.push('\n');
            indent_of(depth, indent, out);
            out.push('}');
        }
        _ => write(value, out),
    }
}

/// Writes `s` as a JSON string. A program that writes its JSON piece by
/// piece and has no numbers in it does not carry the number formatting
/// that `encode` needs, which is most of a small browser app's encoder.
pub fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => write!(out, "\\u{:04x}", c as u32).expect("String"),
            c => out.push(c),
        }
    }
    out.push('"');
}
