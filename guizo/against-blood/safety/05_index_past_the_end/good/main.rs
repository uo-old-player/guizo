// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Asks first whether the place is there.
fn main() {
    let numbers: Vec<u64> = vec![1, 2, 3];
    let place = std::env::args().count().wrapping_add(9);
    println!("{}", if place < numbers.len() { numbers[place] } else { 0 });
}
