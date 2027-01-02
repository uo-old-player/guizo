// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use rayon::prelude::*;

fn fib(n: u32) -> u64 {
    if n < 12 {
        let (mut a, mut b) = (0, 1);
        for _ in 0..n {
            (a, b) = (b, a + b);
        }
        return a;
    }
    let (x, y) = rayon::join(|| fib(n - 1), || fib(n - 2));
    x + y
}

pub fn main() {
    let v: Vec<u64> = (0..100_000).collect();
    let s: u64 = v.par_iter().map(|x| x * x).sum();
    println!("{}", s);
    let evens: Vec<u64> = v.par_iter().filter(|x| *x % 2 == 0).copied().collect();
    println!("{} {:?}", evens.len(), &evens[..4]);
    println!("{}", fib(25));
    let m = (0..1000u32)
        .into_par_iter()
        .map(|i| (i * 7919) % 1009)
        .max();
    println!("{:?}", m);
    let mut w: Vec<u32> = (0..5000).map(|i| (i * 31) % 977).collect();
    w.par_sort_unstable();
    println!("{:?} {}", &w[..5], w[4999]);
}
