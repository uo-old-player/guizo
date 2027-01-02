// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Small crates: versions, identifiers, patterns, a log and random numbers.

mod identifiers;
mod log_lines;
mod patterns;
mod random;
mod versions;

fn main() {
    println!("versions:");
    versions::main();
    println!("identifiers:");
    identifiers::main();
    println!("patterns:");
    patterns::main();
    println!("log_lines:");
    log_lines::main();
    println!("random:");
    random::main();
}
