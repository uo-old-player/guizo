// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Sorts 5,000,000 numbers with the unstable sort of the library. Prints a checksum of the order.
fn main() {
    let n = 5_000_000usize;
    let mut v: Vec<u64> = Vec::with_capacity(n);
    let mut x = 88172645463325252u64;
    for _ in 0..n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.push(x);
    }
    v.sort_unstable();
    let mut sum = 0u64;
    let mut last = 0u64;
    for i in 0..n {
        if v[i] < last {
            println!("not sorted");
            return;
        }
        last = v[i];
        sum = sum.wrapping_mul(31).wrapping_add(last);
    }
    println!("{}", sum);
}
