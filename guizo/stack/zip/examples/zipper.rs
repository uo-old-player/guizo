// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Packs files in a ZIP archive, lists one, and unpacks one in a new folder.
//!
//!     zipper pack ARCHIVE FILE...
//!     zipper list ARCHIVE
//!     zipper unpack ARCHIVE NEW_FOLDER

use std::error::Error;
use std::fs;
use std::path::Path;

use zip::{Archive, Kind, Limits, Writer};

/// The most that this program unpacks: 10,000 entries and 256 MB.
const LIMITS: Limits = Limits { entries: 10_000, each: 1 << 28, total: 1 << 28 };

fn run(words: &[&str]) -> Result<(), Box<dyn Error>> {
    match words {
        ["pack", archive, files @ ..] => {
            let mut writer = Writer::new();
            for file in files {
                writer.add(file, &fs::read(file)?)?;
            }
            fs::write(archive, writer.finish()?)?;
        }
        ["list", archive] => {
            let bytes = fs::read(archive)?;
            for entry in Archive::open(&bytes, LIMITS)?.entries() {
                println!("{:>10} {}", entry.size, entry.name);
            }
        }
        ["unpack", archive, folder] => {
            let bytes = fs::read(archive)?;
            let archive = Archive::open(&bytes, LIMITS)?;
            // The folder has to be new, so nothing in it is a link that leads somewhere else.
            fs::create_dir(folder)?;
            for entry in archive.entries() {
                let path = Path::new(folder).join(&entry.name);
                match entry.kind {
                    Kind::Folder => fs::create_dir_all(&path)?,
                    Kind::Link => return Err(format!("{:?} is a link, and this makes none", entry.name).into()),
                    Kind::File => {
                        fs::create_dir_all(path.parent().unwrap_or(Path::new(folder)))?;
                        fs::write(&path, archive.read(entry)?)?;
                    }
                }
            }
        }
        _ => return Err("usage: zipper pack ARCHIVE FILE... | list ARCHIVE | unpack ARCHIVE NEW_FOLDER".into()),
    }
    Ok(())
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    if let Err(error) = run(&words) {
        eprintln!("zipper: {error}");
        std::process::exit(1);
    }
}
