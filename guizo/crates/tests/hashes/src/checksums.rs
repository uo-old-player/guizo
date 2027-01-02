// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

fn data(n: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push((i * 31 + 7) as u8);
    }
    v
}

pub fn main() {
    for n in [0usize, 1, 55, 56, 63, 64, 65, 119, 1000, 1_000_000] {
        let d = data(n);
        println!("crc {} {:08x}", n, crc32fast::hash(&d));
        println!("adler {} {:08x}", n, adler2::adler32_slice(&d));
        for step in [1usize, 7, 64, 129] {
            let mut c = crc32fast::Hasher::new();
            let mut a = adler2::Adler32::new();
            let mut at = 0;
            while at < d.len() {
                let end = if at + step < d.len() {
                    at + step
                } else {
                    d.len()
                };
                c.update(&d[at..end]);
                a.write_slice(&d[at..end]);
                at = end;
            }
            println!(
                "pieces {} {} {:08x} {:08x}",
                n,
                step,
                c.finalize(),
                a.checksum()
            );
        }
        let half = n / 2;
        let mut left = crc32fast::Hasher::new();
        left.update(&d[..half]);
        let mut right = crc32fast::Hasher::new();
        right.update(&d[half..]);
        left.combine(&right);
        println!("combine {} {:08x}", n, left.finalize());
    }
}
