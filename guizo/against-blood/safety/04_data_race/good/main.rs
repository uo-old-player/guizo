// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Each thread has its own number.
fn add(total: &mut u64) {
    for _ in 0..1_000_000u32 {
        *total = total.wrapping_add(1);
    }
}

fn main() {
    let mut left = 0u64;
    let mut right = 0u64;
    std::thread::scope(|s| {
        s.spawn(|| add(&mut left));
        s.spawn(|| add(&mut right));
    });
    println!("{}", left.wrapping_add(right));
}
