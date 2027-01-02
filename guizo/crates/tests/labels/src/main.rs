// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The derives of `displaydoc` and `zerofrom`.

mod displaydoc_0_2;
mod zerofrom_0_1;

fn main() {
    println!("displaydoc_0_2:");
    displaydoc_0_2::main();
    println!("zerofrom_0_1:");
    zerofrom_0_1::main();
}
