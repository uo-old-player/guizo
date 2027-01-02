// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Tables of other crates, three versions of `hashbrown` among them.

mod indexmap_2_14;
mod lru_0_18;
mod with_hashbrown_0_15;
mod with_hashbrown_0_16;
mod with_hashbrown_0_17;

fn main() {
    println!("hashbrown_0_15:");
    with_hashbrown_0_15::main();
    println!("hashbrown_0_16:");
    with_hashbrown_0_16::main();
    println!("hashbrown_0_17:");
    with_hashbrown_0_17::main();
    println!("indexmap_2_14:");
    indexmap_2_14::main();
    println!("lru_0_18:");
    lru_0_18::main();
}
