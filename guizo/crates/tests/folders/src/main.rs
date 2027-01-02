// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! A crate that takes a module and text from outside its own folder.

fn main() {
    println!("{} {}", inner::greetings::hello("you"), inner::greetings::parting::bye());
    print!("{}", inner::NOTE);
    println!("{} {}", inner::BYTES.len(), inner::own() + inner::NINE);
}
