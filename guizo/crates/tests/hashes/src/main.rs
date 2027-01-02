// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! SHA-1 and SHA-2 in two versions each, and checksums. Nobody has reviewed these for secrets.

mod checksums;
mod sha_0_10;
mod sha_0_11;

fn main() {
    println!("sha_0_10:");
    sha_0_10::main();
    println!("sha_0_11:");
    sha_0_11::main();
    println!("checksums:");
    checksums::main();
}
