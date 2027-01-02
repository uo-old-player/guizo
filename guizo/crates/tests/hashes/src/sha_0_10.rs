// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use hmac::{Hmac, Mac};
use sha1_0_10::Sha1;
use sha2_0_10::{Digest, Sha224, Sha256, Sha384, Sha512};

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
        for key_len in [0usize, 20, 64, 65, 200] {
            let key = data(key_len);
            let mut m = Hmac::<Sha256>::new_from_slice(&key).unwrap();
            m.update(&d);
            let mut tag = m.finalize().into_bytes();
            println!("hmac256 {} {} {}", n, key_len, hex(&tag));
            let mut v = Hmac::<Sha256>::new_from_slice(&key).unwrap();
            v.update(&d);
            println!("right {}", v.clone().verify_slice(&tag).is_ok());
            println!("short {}", v.clone().verify_slice(&tag[..31]).is_ok());
            println!(
                "left {}",
                v.clone().verify_truncated_left(&tag[..16]).is_ok()
            );
            tag[31] ^= 1;
            println!("wrong {}", v.verify_slice(&tag).is_ok());

            let mut m = Hmac::<Sha1>::new_from_slice(&key).unwrap();
            m.update(&d);
            let mut tag = m.finalize().into_bytes();
            println!("hmac1 {} {} {}", n, key_len, hex(&tag));
            let mut v = Hmac::<Sha1>::new_from_slice(&key).unwrap();
            v.update(&d);
            println!("right {}", v.clone().verify_slice(&tag).is_ok());
            tag[0] ^= 0x80;
            println!("wrong {}", v.verify_slice(&tag).is_ok());
        }
    }
}
