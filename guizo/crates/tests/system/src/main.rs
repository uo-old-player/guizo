// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What asks the system: `libc`, files in memory, and random bytes.

mod libc_0_2;
mod memmap2_0_9;
mod with_getrandom_0_2;
mod with_getrandom_0_4;

/// A file of this run, so that two runs at once don't share it.
fn place(name: &str) -> String {
    let folder = std::env::temp_dir();
    format!("{}/guizo-{name}-{}", folder.display(), std::process::id())
}

fn main() {
    println!("libc_0_2:");
    libc_0_2::main();
    println!("memmap2_0_9:");
    memmap2_0_9::main();
    println!("getrandom_0_2:");
    with_getrandom_0_2::main();
    println!("getrandom_0_4:");
    with_getrandom_0_4::main();
}
