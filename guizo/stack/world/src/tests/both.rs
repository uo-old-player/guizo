// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The same calls to the real files and to those in memory, which have to say the same.

use crate::{Clock, Files, Kind, Memory, System};
use std::io;
use std::time::Duration;

/// A real folder that goes away in the end.
struct Folder(String);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("world-{name}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Folder(path.to_str().unwrap().to_string())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, most: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as usize % most
    }
}

/// What a call said, with an error as its kind.
fn said<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("{:?}", error.kind()),
    }
}

fn call(files: &impl Files, root: &str, which: usize, a: &str, b: &str, byte: u8) -> String {
    let (a, b) = (format!("{root}/{a}"), format!("{root}/{b}"));
    match which {
        0 | 1 => said(files.write(&a, &[byte; 3])),
        2 => said(files.append(&a, &[byte])),
        3 | 4 => said(files.make_folder(&a)),
        5 | 6 => said(files.rename(&a, &b)),
        7 => said(files.remove(&a)),
        8 => said(files.remove_folder(&a)),
        9 => said(files.list(&a)),
        10 => said(files.read(&a)),
        11 => said(files.sync(&a)),
        _ => said(files.kind(&a)),
    }
}

/// All that is under `path`, with the bytes of the files.
fn whole(files: &impl Files, path: &str) -> String {
    let mut text = String::new();
    for name in files.list(path).unwrap() {
        let below = format!("{path}/{name}");
        text += &format!("{name}(");
        match files.kind(&below).unwrap().unwrap() {
            Kind::Folder => text += &whole(files, &below),
            Kind::File => text += &format!("{:?}", files.read(&below).unwrap()),
        }
        text += ")";
    }
    text
}

#[test]
fn memory_says_what_the_real_files_say() {
    let paths = ["a", "b", "a/a", "a/b", "b/a", "a/a/a", "a/../b", "./a"];
    let mut chance = Chance(0x2545_F491_4F6C_DD1D);
    let mut errors = 0;
    for round in 0..40 {
        let folder = Folder::new(&format!("both-{round}"));
        let memory = Memory::new();
        memory.make_folder("root").unwrap();
        let mut done = Vec::new();
        for _ in 0..60 {
            let (which, byte) = (chance.below(13), chance.below(256) as u8);
            let (a, b) = (paths[chance.below(paths.len())], paths[chance.below(paths.len())]);
            let real = call(&System, &folder.0, which, a, b, byte);
            let ours = call(&memory, "root", which, a, b, byte);
            done.push(format!("{which} {a} {b}: {real}"));
            assert_eq!(ours, real, "{done:#?}");
            errors += usize::from(real.starts_with(|it: char| it.is_ascii_uppercase()) && !real.starts_with("Some"));
        }
        assert_eq!(whole(&memory, "root"), whole(&System, &folder.0), "{done:#?}");
    }
    // Of the 2,400 calls many failed and many did not.
    assert!((400..2000).contains(&errors), "{errors}");
}

#[test]
fn the_real_clock_goes_on() {
    let (now, ticks) = (System.now(), System.ticks());
    System.sleep(Duration::from_millis(5));
    assert!(System.ticks() - ticks >= Duration::from_millis(5));
    assert!(now > Duration::from_secs(1_767_225_600), "it is after 2025");
}
