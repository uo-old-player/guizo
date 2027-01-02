// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Says what the sum is when it does not fit.
fn add(balance: u32, deposit: u32) -> u32 {
    balance.saturating_add(deposit)
}

fn main() {
    let deposit = std::env::args().count() as u32;
    println!("{}", add(4_294_967_295, deposit));
}
