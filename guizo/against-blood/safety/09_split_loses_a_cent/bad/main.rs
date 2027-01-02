// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Promises parts that add up to the price, and forgets what is left of the division. Give it an argument to have a price that does not divide.
/// The parts of a price. They must add up to it.
fn split(total: u64, count: u64) -> Vec<u64> {
    let least = total / count;
    let left = 0;
    let mut parts: Vec<u64> = Vec::new();
    for i in 0..count {
        parts.push(if i < left { least + 1 } else { least });
    }
    debug_assert_eq!(parts.iter().sum::<u64>(), total);
    parts
}

fn main() {
    let total = if std::env::args().count() > 1 { 10_000 } else { 9_000 };
    println!("{:?}", split(total, 3));
}
