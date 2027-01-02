// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use sha1_0_11::Sha1;
use sha2_0_11::{Digest, Sha224, Sha256, Sha384, Sha512};

fn data(n: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push((i * 31 + 7) as u8);
    }
    v
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

pub fn main() {
    for n in [0usize, 1, 55, 56, 63, 64, 65, 119, 1000, 1_000_000] {
        let d = data(n);
        println!("sha256 {} {}", n, hex(&Sha256::digest(&d)));
        println!("sha224 {} {}", n, hex(&Sha224::digest(&d)));
        println!("sha512 {} {}", n, hex(&Sha512::digest(&d)));
        println!("sha384 {} {}", n, hex(&Sha384::digest(&d)));
        println!("sha1 {} {}", n, hex(&Sha1::digest(&d)));
        for step in [1usize, 7, 64, 129] {
            let mut a = Sha256::new();
            let mut b = Sha1::new();
            let mut c = Sha512::new();
            let mut at = 0;
            while at < d.len() {
                let end = if at + step < d.len() {
                    at + step
                } else {
                    d.len()
                };
                a.update(&d[at..end]);
                b.update(&d[at..end]);
                c.update(&d[at..end]);
                at = end;
            }
            println!(
                "pieces {} {} {} {} {}",
                n,
                step,
                hex(&a.finalize()),
                hex(&b.finalize()),
                hex(&c.finalize())
            );
        }
    }
}
