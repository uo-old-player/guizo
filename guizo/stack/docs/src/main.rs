// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/docs/src/main.rs, commit
// a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//! `docs CRATE [OUT]`: writes the API pages of the crate in the folder
//! CRATE to OUT (default `doc`) from its doc comments.

use std::path::Path;

const USAGE: &str = "usage: docs CRATE [OUT]   (OUT defaults to doc)";

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (dir, out) = match words.as_slice() {
        [flag] if flag == "-h" || flag == "--help" => {
            println!("{USAGE}");
            return;
        }
        [dir] if !dir.starts_with('-') => (dir.as_str(), "doc"),
        [dir, out] if !dir.starts_with('-') && !out.starts_with('-') => (dir.as_str(), out.as_str()),
        _ => {
            eprintln!("docs: {USAGE}");
            std::process::exit(2);
        }
    };
    match docs::run::generate(Path::new(dir), Path::new(out)) {
        Ok(pages) => {
            for page in pages {
                println!("{out}/{page}");
            }
        }
        Err(e) => {
            eprintln!("docs: {e}");
            std::process::exit(1);
        }
    }
}
