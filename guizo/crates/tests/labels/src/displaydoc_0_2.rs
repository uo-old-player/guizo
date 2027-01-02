// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use displaydoc::Display;

#[derive(Display, Debug)]
enum Oops {
    /// could not read {0}
    Read(String),
    /// line {line} is too long ({len} bytes)
    Long { line: u32, len: usize },
    /// nothing to do
    Nothing,
}

pub fn main() {
    println!("{}", Oops::Read("x".to_string()));
    println!("{}", Oops::Long { line: 3, len: 900 });
    println!("{}", Oops::Nothing);
}
