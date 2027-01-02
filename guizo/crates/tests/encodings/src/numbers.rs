// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

pub fn main() {
    let mut i = itoa::Buffer::new();
    for n in [0i64, -1, 12345, i64::MIN, i64::MAX] {
        println!("{}", i.format(n));
    }
    println!("{}", i.format(u128::MAX));
    let mut r = ryu::Buffer::new();
    for x in [
        0.0f64,
        1.5,
        -2.25,
        1e300,
        5e-324,
        0.1,
        f64::NAN,
        f64::INFINITY,
    ] {
        println!("{}", r.format(x));
    }
    println!("{}", r.format(3.4f32));
}
