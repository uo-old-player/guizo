// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `self-replace` as a program uses it. Copies of this program replace and delete themselves.

use std::path::Path;
use std::process::Command;

fn run(program: &Path, what: &str) {
    let done = Command::new(program).arg(what).status().unwrap();
    println!("{what}: {}", done.success());
}

fn main() -> std::io::Result<()> {
    let own = std::env::current_exe()?;
    let dir = std::env::temp_dir().join(format!("guizo-swap-{}", std::process::id()));
    match std::env::args().nth(1).as_deref() {
        Some("replace") => {
            let new = own.with_file_name("new");
            std::fs::write(&new, "the new one")?;
            self_replace::self_replace(&new)?;
            let missing = self_replace::self_replace("/nowhere/at/all").unwrap_err();
            println!("{:?} {missing}", missing.kind());
        }
        Some("delete") => self_replace::self_delete()?,
        _ => {
            std::fs::create_dir_all(&dir)?;
            for what in ["replace", "delete"] {
                let copy = dir.join(what);
                std::fs::copy(&own, &copy)?;
                run(&copy, what);
                println!("{:?}", std::fs::read(&copy).map_err(|why| why.kind()));
            }
            std::fs::remove_dir_all(&dir)?;
        }
    }
    Ok(())
}
