// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Numbers and bytes as text, and what a text has that nobody asked for.

mod ignored;
mod numbers;
mod with_base64_0_22;
mod with_base64_0_23;

fn main() {
    println!("base64_0_22:");
    with_base64_0_22::main();
    println!("base64_0_23:");
    with_base64_0_23::main();
    println!("numbers:");
    numbers::main();
    println!("ignored:");
    ignored::main();
}
