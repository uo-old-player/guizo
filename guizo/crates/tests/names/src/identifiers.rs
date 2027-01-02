// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use uuid::Uuid;

pub fn main() {
    let u = Uuid::parse_str("67e55044-10b1-426f-9247-bb680e5fe0c8").unwrap();
    println!("{} {} {}", u, u.simple(), u.urn());
    println!("{} {:?}", u.get_version_num(), u.get_variant());
    println!("{:?}", u.as_fields());
    println!(
        "{}",
        Uuid::from_u128(0x1234567890abcdef1234567890abcdef).braced()
    );
    println!("{}", Uuid::nil().is_nil());
    println!("{}", Uuid::parse_str("nope").unwrap_err());
}
