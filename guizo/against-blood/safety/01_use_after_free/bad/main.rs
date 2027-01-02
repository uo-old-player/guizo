// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Gives a list away, which frees it, and reads it after.
fn consume(words: Vec<String>) -> usize {
    words.len()
}

fn main() {
    let mut words: Vec<String> = Vec::new();
    words.push(String::from("a word that is long enough to live on the heap"));
    let count = consume(words);
    println!("{} {}", count, words[0]);
}
