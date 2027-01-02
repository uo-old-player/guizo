// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Counts the words of a file with the hash map of the library. Prints the twenty most common ones.
use std::collections::HashMap;

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read(&path).unwrap();
    let mut counts: HashMap<Vec<u8>, u64> = HashMap::new();
    let mut total = 0u64;
    let n = text.len();
    let mut at = 0usize;
    while at < n {
        while at < n && text[at] <= 32 {
            at += 1;
        }
        let start = at;
        while at < n && text[at] > 32 {
            at += 1;
        }
        if at > start {
            total += 1;
            let word = &text[start..at];
            if let Some(c) = counts.get_mut(word) {
                *c += 1;
            } else {
                counts.insert(word.to_vec(), 1);
            }
        }
    }
    let mut all: Vec<(Vec<u8>, u64)> = counts.into_iter().collect();
    all.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    println!("{} {}", total, all.len());
    for i in 0..20usize {
        println!("{} {}", std::str::from_utf8(&all[i].0).unwrap(), all[i].1);
    }
}
