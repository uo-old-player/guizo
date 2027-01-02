// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Holds a view of an element while the list grows and moves it.
fn main() {
    let mut words: Vec<String> = Vec::new();
    words.push(String::from("a word that is long enough to live on the heap"));
    let first = words.first().unwrap();
    for _ in 0..1000u32 {
        words.push(String::from("one more word that is long enough"));
    }
    println!("{}", first);
}
