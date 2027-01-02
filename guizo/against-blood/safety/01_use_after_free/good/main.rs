// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Copies the word before it gives the list away.
fn consume(words: Vec<String>) -> usize {
    words.len()
}

fn main() {
    let mut words: Vec<String> = Vec::new();
    words.push(String::from("a word that is long enough to live on the heap"));
    let first = words[0].clone();
    let count = consume(words);
    println!("{} {}", count, first);
}
