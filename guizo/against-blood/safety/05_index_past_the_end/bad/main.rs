// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Reads place 10 of a list of three.
fn main() {
    let numbers: Vec<u64> = vec![1, 2, 3];
    let place = std::env::args().count().wrapping_add(9);
    println!("{}", numbers[place]);
}
