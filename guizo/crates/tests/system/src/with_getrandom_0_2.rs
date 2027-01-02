// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

pub fn main() {
    let mut a = [0u8; 64];
    let mut b = [0u8; 64];
    println!("{:?}", getrandom_0_2::getrandom(&mut a));
    println!("{:?}", getrandom_0_2::getrandom(&mut b));
    println!("{} {} {}", a != b, a.iter().any(|&x| x != 0), a.len());
    let mut empty = [0u8; 0];
    println!("{:?}", getrandom_0_2::getrandom(&mut empty));
    let e = getrandom_0_2::Error::from(
        std::num::NonZeroU32::new(getrandom_0_2::Error::CUSTOM_START + 7).unwrap(),
    );
    println!("{} {:?}", e.code(), e.raw_os_error());
}
