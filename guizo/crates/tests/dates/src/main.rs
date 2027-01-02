// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Dates of `chrono`, and as JSON.

mod calendar;
mod json;

fn main() {
    println!("calendar:");
    calendar::main();
    println!("json:");
    json::main();
}
