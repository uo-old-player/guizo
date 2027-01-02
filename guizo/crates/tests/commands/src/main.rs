// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A command line of `clap` with its derive: subcommands, help and errors.

mod cli;

fn main() {
    println!("cli:");
    cli::main();
}
