// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Reads a JSON file into a tree with a parser written here, and writes the tree back.
use std::io::Write;

enum Value {
    Null,
    Bool(bool),
    Number(i64),
    Text(Vec<u8>),
    List(Vec<Value>),
    Object(Vec<Field>),
}

struct Field {
    key: Vec<u8>,
    value: Value,
}

fn space(d: &[u8], at: &mut usize) {
    while *at < d.len() && d[*at] <= 32 {
        *at += 1;
    }
}

fn text(d: &[u8], at: &mut usize) -> Vec<u8> {
    *at += 1;
    let mut out: Vec<u8> = Vec::new();
    loop {
        let start = *at;
        while d[*at] != b'"' && d[*at] != b'\\' {
            *at += 1;
        }
        out.extend_from_slice(&d[start..*at]);
        let c = d[*at];
        *at += 1;
        if c == b'"' {
            return out;
        }
        let e = d[*at];
        *at += 1;
        out.push(if e == b'n' {
            10
        } else if e == b't' {
            9
        } else {
            e
        });
    }
}

fn number(d: &[u8], at: &mut usize) -> i64 {
    let minus = d[*at] == b'-';
    if minus {
        *at += 1;
    }
    let mut n = 0i64;
    while *at < d.len() && d[*at] >= 48 && d[*at] <= 57 {
        n = n * 10 + (d[*at] - 48) as i64;
        *at += 1;
    }
    if minus { -n } else { n }
}

fn value(d: &[u8], at: &mut usize) -> Value {
    space(d, at);
    let c = d[*at];
    if c == b'{' {
        *at += 1;
        let mut fields: Vec<Field> = Vec::new();
        space(d, at);
        if d[*at] == b'}' {
            *at += 1;
            return Value::Object(fields);
        }
        loop {
            space(d, at);
            let key = text(d, at);
            space(d, at);
            *at += 1;
            let value = value(d, at);
            fields.push(Field { key, value });
            space(d, at);
            *at += 1;
            if d[*at - 1] == b'}' {
                return Value::Object(fields);
            }
        }
    }
    if c == b'[' {
        *at += 1;
        let mut items: Vec<Value> = Vec::new();
        space(d, at);
        if d[*at] == b']' {
            *at += 1;
            return Value::List(items);
        }
        loop {
            items.push(value(d, at));
            space(d, at);
            *at += 1;
            if d[*at - 1] == b']' {
                return Value::List(items);
            }
        }
    }
    if c == b'"' {
        return Value::Text(text(d, at));
    }
    if c == b't' {
        *at += 4;
        return Value::Bool(true);
    }
    if c == b'f' {
        *at += 5;
        return Value::Bool(false);
    }
    if c == b'n' {
        *at += 4;
        return Value::Null;
    }
    Value::Number(number(d, at))
}

fn write_text(s: &[u8], out: &mut Vec<u8>) {
    out.push(b'"');
    for i in 0..s.len() {
        let c = s[i];
        if c == b'"' || c == b'\\' {
            out.push(b'\\');
            out.push(c);
        } else if c == 10 {
            out.push(b'\\');
            out.push(b'n');
        } else if c == 9 {
            out.push(b'\\');
            out.push(b't');
        } else {
            out.push(c);
        }
    }
    out.push(b'"');
}

fn write_number(n: i64, out: &mut Vec<u8>) {
    let mut digits = [0u8; 20];
    let mut at = 20usize;
    let mut rest = if n < 0 { (-n) as u64 } else { n as u64 };
    loop {
        at -= 1;
        digits[at] = 48 + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if n < 0 {
        out.push(b'-');
    }
    out.extend_from_slice(&digits[at..20]);
}

fn write(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Null => out.extend_from_slice(b"null"),
        Value::Bool(b) => {
            if *b {
                out.extend_from_slice(b"true")
            } else {
                out.extend_from_slice(b"false")
            }
        }
        Value::Number(n) => write_number(*n, out),
        Value::Text(s) => write_text(s, out),
        Value::List(items) => {
            out.push(b'[');
            for i in 0..items.len() {
                if i > 0 {
                    out.push(b',');
                }
                write(&items[i], out);
            }
            out.push(b']');
        }
        Value::Object(fields) => {
            out.push(b'{');
            for i in 0..fields.len() {
                if i > 0 {
                    out.push(b',');
                }
                write_text(&fields[i].key, out);
                out.push(b':');
                write(&fields[i].value, out);
            }
            out.push(b'}');
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read(&path).unwrap();
    let mut at = 0usize;
    let tree = value(&text, &mut at);
    let mut out: Vec<u8> = Vec::new();
    write(&tree, &mut out);
    std::io::stdout().write_all(&out).unwrap();
}
