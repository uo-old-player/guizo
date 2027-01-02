// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

pub fn main() {
    let mut a = [0u8; 64];
    let mut b = [0u8; 64];
    println!("{:?}", getrandom_0_4::fill(&mut a));
    println!("{:?}", getrandom_0_4::fill(&mut b));
    println!("{} {}", a != b, a.iter().any(|&x| x != 0));
    let x = getrandom_0_4::u64().unwrap();
    let y = getrandom_0_4::u64().unwrap();
    println!("{} {}", x != y, getrandom_0_4::u32().is_ok());
}
