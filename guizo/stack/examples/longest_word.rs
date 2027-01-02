// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Two functions that do the same, and what each allocates.

use allocations::{Counting, try_at_most};

#[global_allocator]
static COUNTING: Counting = Counting;

/// The longest word of a text. It makes a list of the words first, and has no need to.
fn longest(text: &str) -> &str {
    let mut words = Vec::with_capacity(4);
    words.extend(text.split(' '));
    words.into_iter().max_by_key(|word| word.len()).unwrap_or("")
}

/// The same without the list.
fn longest_without_list(text: &str) -> &str {
    text.split(' ').max_by_key(|word| word.len()).unwrap_or("")
}

fn main() {
    let text = "no word of this is longer than the lengthiest";
    for (name, find) in [("longest", longest as fn(&str) -> &str), ("longest_without_list", longest_without_list)] {
        match try_at_most(0, || find(text)) {
            Ok(word) => println!("{name}: {word}, and it allocates nothing"),
            Err(too_many) => println!("{name}: {too_many}"),
        }
    }
}
