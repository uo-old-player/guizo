// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use fancy_regex::Regex;

pub fn main() {
    let back = Regex::new(r"(\w+) \1").unwrap();
    println!("{}", back.is_match("the the cat").unwrap());
    let m = back.find("a cat cat sat").unwrap().unwrap();
    println!("{} {} {}", m.start(), m.end(), m.as_str());
    let look = Regex::new(r"\d+(?=px)").unwrap();
    for m in look.find_iter("10px 20em 30px") {
        println!("{}", m.unwrap().as_str());
    }
    let caps = Regex::new(r"(?<key>\w+)=(?<value>\d+)(?!\d)")
        .unwrap()
        .captures("a: size=42;")
        .unwrap()
        .unwrap();
    println!(
        "{} {}",
        caps.name("key").unwrap().as_str(),
        caps.get(2).unwrap().as_str()
    );
    println!(
        "{}",
        Regex::new(r"(?<=\$)\d+")
            .unwrap()
            .replace_all("$15 and 20 and $7", "N")
    );
    println!("{}", Regex::new(r"(").unwrap_err());
}
