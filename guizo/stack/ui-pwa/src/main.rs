// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/ui-pwa/src/main.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0
//! `ui_pwa DIR NAME SHELL FILE...`: writes `manifest.webmanifest` and
//! `sw.js` into DIR for an app named NAME that keeps FILE... (paths under
//! DIR) offline, with SHELL, one of them, the page shown when a navigation
//! finds no network.

use std::path::Path;

use ui_pwa::{write, Manifest};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, name, shell, files @ ..] = args.as_slice() else {
        eprintln!("usage: ui_pwa DIR NAME SHELL FILE...");
        std::process::exit(2);
    };
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    match write(Path::new(dir), &Manifest::new(name), shell, &files) {
        Ok(written) => {
            for path in written {
                println!("{}", path.display());
            }
        }
        Err(e) => {
            eprintln!("ui_pwa: {e:?}");
            std::process::exit(1);
        }
    }
}
