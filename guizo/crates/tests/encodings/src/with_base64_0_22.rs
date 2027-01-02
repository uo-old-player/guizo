// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use base64_0_22::Engine as _;
use base64_0_22::engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD};

pub fn main() {
    let data: Vec<u8> = (0..200u32).map(|i| (i * 7 % 256) as u8).collect();
    for n in [0usize, 1, 2, 3, 4, 31, 32, 33, 200] {
        let s = STANDARD.encode(&data[..n]);
        let u = URL_SAFE_NO_PAD.encode(&data[..n]);
        println!("{n} {s} {u} {}", STANDARD.decode(&s).unwrap() == &data[..n]);
    }
    println!(
        "{} {}",
        STANDARD_NO_PAD.encode(b"hi"),
        URL_SAFE.encode(b"\xfb\xff")
    );
    println!("{:?}", STANDARD.decode("a!b="));
    println!("{:?}", STANDARD.decode("aGk"));
    let mut out = String::new();
    STANDARD.encode_string(b"a longer line of text", &mut out);
    println!("{out}");
}
