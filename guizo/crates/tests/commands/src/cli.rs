// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "tool", version = "1.2.3", about = "A small tool")]
struct Cli {
    /// Say more
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,
    /// Where to read the settings from
    #[arg(long, default_value = "tool.toml")]
    config: String,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add numbers
    Add {
        #[arg(required = true)]
        values: Vec<i64>,
        #[arg(short, long)]
        label: Option<String>,
    },
    /// Show a thing
    Show {
        name: String,
        #[arg(short, long, default_value_t = 3)]
        times: u32,
        #[arg(long, value_enum, default_value_t = Color::Red)]
        color: Color,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum Color {
    Red,
    Green,
}

pub fn main() {
    let cases: &[&[&str]] = &[
        &["tool", "add", "1", "2", "39"],
        &["tool", "-vv", "--config", "x.toml", "add", "-l", "sum", "5"],
        &["tool", "show", "box"],
        &["tool", "show", "box", "--times=7", "--color", "green"],
        &["tool", "show", "box", "--color", "blue"],
        &["tool", "show", "box", "--times", "many"],
        &["tool", "add"],
        &["tool", "ad", "1"],
        &["tool", "--verbos", "add", "1"],
        &["tool"],
        &["tool", "--help"],
        &["tool", "--version"],
        &["tool", "show", "--help"],
    ];
    for case in cases {
        match Cli::try_parse_from(case.iter()) {
            Ok(cli) => println!("{:?}", cli),
            Err(e) => println!("kind {:?} code {}\n{}", e.kind(), e.exit_code(), e.render()),
        }
    }
    println!("{}", Cli::command().render_long_help());
}
