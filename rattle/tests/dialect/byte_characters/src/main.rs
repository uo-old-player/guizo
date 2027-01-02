// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `TryFrom<u8>` for a `char`, which can't fail, and the old name of `LayoutError`.

#[allow(deprecated)]
use std::alloc::LayoutErr;
use std::convert::TryFrom;

fn main() {
    let shown: Vec<char> = [65u8, 233].iter().map(|&byte| char::try_from(byte).unwrap()).collect();
    println!("{:?}", shown);
    let none: Option<LayoutErr> = None;
    println!("{}", none.is_none());
}
