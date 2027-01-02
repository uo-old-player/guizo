// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Two threads add to one number at the same time.
fn add(total: &mut u64) {
    for _ in 0..1_000_000u32 {
        *total = total.wrapping_add(1);
    }
}

fn main() {
    let mut total = 0u64;
    std::thread::scope(|s| {
        s.spawn(|| add(&mut total));
        s.spawn(|| add(&mut total));
    });
    println!("{}", total);
}
