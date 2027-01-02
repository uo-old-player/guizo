// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// The list lives as long as its view.
fn main() {
    let words = vec![String::from("a word that is long enough to live on the heap")];
    let first = words.first().unwrap();
    println!("{}", first);
}
