// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `fs::write` of a reference to a `&str` or a `&[u8]`, as a loop over a list of them gives.

use std::{env, fs};

fn main() {
    let path = env::temp_dir().join("written_references");
    for text in ["one", "two"].iter() {
        println!("{}", fs::write(&path, text).is_ok());
    }
    println!("{:?}", fs::read_to_string(&path).ok());
    let bytes: &[u8] = b"three";
    println!("{}", fs::write(&path, &bytes).is_ok());
    println!("{:?}", fs::read_to_string(&path).ok());
}
