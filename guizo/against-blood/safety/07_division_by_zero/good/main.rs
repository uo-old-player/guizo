// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Asks first whether the number is zero.
fn share(total: u64, people: u64) -> u64 {
    if people == 0 { 0 } else { total / people }
}

fn main() {
    let people = if std::env::args().count() > 5 { 3 } else { 0 };
    println!("{}", share(100, people));
}
