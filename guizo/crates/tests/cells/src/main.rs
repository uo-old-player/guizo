// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `once_cell`, `filetime` 0.2.29, and the groups of a match of `regex` with `[]`.

use std::fs;

use filetime::FileTime;
use once_cell::sync::{Lazy, OnceCell};
use regex::{Captures, Regex};

static WORDS: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?<name>[a-z]+)=(?<value>\d+)(;)?").unwrap());
static ONCE: OnceCell<String> = OnceCell::new();

fn main() -> std::io::Result<()> {
    for found in WORDS.captures_iter("a=1;bee=22;sea=333") {
        let name: &str = &found["name"];
        let value: u32 = found[2].parse().unwrap();
        println!("{name} {value} {} {} {}", &found[0], found[1].len(), name == &found[1]);
    }
    println!("{}", WORDS.replace_all("x=5;y=6", |found: &Captures| format!("{}:{}", &found["value"], &found["name"])));
    let last = WORDS.captures("z=9").unwrap();
    println!("{:?} {:?}", last.get(3).is_none(), std::panic::catch_unwind(|| ()).is_ok());

    println!("{:?} {}", ONCE.get(), ONCE.get_or_init(|| "first".to_string()));
    println!("{:?} {:?}", ONCE.set("second".to_string()), ONCE.get());
    let one: OnceCell<Vec<u8>> = OnceCell::with_value(vec![1, 2]);
    let mut two = OnceCell::new();
    two.clone_from(&one);
    println!("{:?} {}", two, one == two);

    let path = std::env::temp_dir().join(format!("guizo-cells-{}", std::process::id()));
    fs::write(&path, "x")?;
    filetime::set_file_times(&path, FileTime::from_unix_time(1000, 0), FileTime::from_unix_time(2_000_000_000, 5000))?;
    let about = fs::metadata(&path)?;
    println!("{} {}", FileTime::from_last_access_time(&about), FileTime::from_last_modification_time(&about));
    fs::remove_file(&path)?;
    println!("{:?}", filetime::set_file_mtime(&path, FileTime::zero()).unwrap_err().kind());
    Ok(())
}
