// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! What two crates share is in the folder beside this one.

#[path = "../../shared/greetings.rs"]
pub mod greetings;

include!("../../shared/numbers.rs");

pub const NOTE: &str = include_str!("../../shared/note.txt");
pub const BYTES: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../shared/note.txt"));

#[path = "other/own.rs"]
mod hidden;

pub fn own() -> u8 {
    hidden::own()
}
