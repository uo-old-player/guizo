// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! TOML with the keys in the order of the text.

fn main() {
    let mut table: toml::Table = "z = 1\nm = { b = 2, a = 3 }\nc = 4\nd = 5\n[y]\nk = 1\n[x]\nk = 2".parse().unwrap();
    println!("{table}");
    println!("{:?}", table.keys().collect::<Vec<_>>());
    println!("{} {}", table["m"]["a"], table.contains_key("c"));
    table.remove("c");
    table.insert("b".to_string(), toml::Value::from(6));
    println!("{}", toml::to_string_pretty(&table).unwrap());
    println!("{}", toml::from_str::<toml::Table>("q = 1\nq = 2").unwrap_err());
}
