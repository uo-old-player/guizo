// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Item {
    name: String,
    size: u32,
}

pub fn main() {
    let text = r#"{"name":"a","size":3,"extra":1,"more":{"x":[1,2]}}"#;
    let mut de = serde_json::Deserializer::from_str(text);
    let mut unused = Vec::new();
    let item: Item =
        serde_ignored::deserialize(&mut de, |path| unused.push(path.to_string())).unwrap();
    println!("{item:?} {} {}", item.name, item.size);
    println!("{unused:?}");
}
