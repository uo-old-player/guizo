// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use rand::rngs::SmallRng;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

pub fn main() {
    let mut r = SmallRng::seed_from_u64(42);
    let a: u64 = r.gen();
    let b = r.gen_range(0..100);
    let c: f64 = r.gen();
    println!("{} {} {:.12} {}", a, b, c, r.gen_bool(0.3));
    let mut v: Vec<u32> = (0..20).collect();
    v.shuffle(&mut r);
    println!("{:?} {:?}", v, v.choose(&mut r));
}
