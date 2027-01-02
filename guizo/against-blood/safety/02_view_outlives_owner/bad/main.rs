// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Keeps a view of a list that is already freed.
fn main() {
    let first: &String;
    {
        let words = vec![String::from("a word that is long enough to live on the heap")];
        first = words.first().unwrap();
    }
    println!("{}", first);
}
