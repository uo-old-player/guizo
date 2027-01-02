// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Keeps every number.
/// Puts the numbers in order. There must be as many as before.
fn put_in_order(numbers: &[u64]) -> Vec<u64> {
    let mut out: Vec<u64> = numbers.to_vec();
    out.sort_unstable();
    debug_assert_eq!(out.len(), numbers.len());
    out
}

fn main() {
    let mut numbers: Vec<u64> = vec![3, 1, 2];
    if std::env::args().count() > 1 {
        numbers.push(1);
    }
    println!("{:?}", put_in_order(&numbers));
}
