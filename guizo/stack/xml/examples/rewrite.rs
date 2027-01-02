// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Reads each XML file that it is given, and writes the same document to FILE.out, in UTF-8, with every namespace
//! declared where it is needed and without comments. It says which files are no XML, and where, and ends with 1 if one
//! is not.

use xml::{parse, write, Limits};

fn rewrite(file: &str) -> Result<(), String> {
    let bytes = std::fs::read(file).map_err(|error| error.to_string())?;
    let root = parse(&bytes, Limits::default()).map_err(|error| error.to_string())?;
    std::fs::write(format!("{file}.out"), write(&root)?).map_err(|error| error.to_string())
}

fn main() {
    let mut all_good = true;
    for file in std::env::args().skip(1) {
        if let Err(error) = rewrite(&file) {
            println!("{file}: {error}");
            all_good = false;
        }
    }
    if !all_good {
        std::process::exit(1);
    }
}
