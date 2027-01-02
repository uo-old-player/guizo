// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A project with a crate that Guizo can't build, since SQLite is below it. Nothing here says so: the mark is in
//! the `Cargo.toml` of that crate.

use serde::Serialize;
use shelf::{Book, Kind, MOST, Shelf, Trouble};

#[derive(Serialize)]
struct Line {
    title: String,
    year: Option<i32>,
    kind: String,
}

fn book(title: &str, year: Option<i32>, kind: Kind) -> Book {
    Book { title: title.to_string(), year, kind }
}

fn main() -> Result<(), Trouble> {
    println!("SQLite {}", shelf::version());
    println!("{} {:?}", shelf::sum(&[1.5, 2.25], true), shelf::swap((7, "seven".to_string())));

    let mut shelf = Shelf::open("mine", MOST)?;
    println!("{:?}", Shelf::open("yours", MOST + 1).err());
    println!("{:?}", shelf.add(&book("Os Lusíadas", Some(1572), Kind::Verse { lines: 8816 })));
    println!("{:?}", shelf.add(&book("Os Lusíadas", None, Kind::default())));
    let more = [book("Grande Sertão", Some(1956), Kind::Prose), book("Xilogravuras", None, Kind::Other('ñ', -0.5))];
    println!("{} more", shelf.add_all(&more));

    for Book { title, year, kind } in shelf.books(None) {
        let line = Line { title, year, kind: format!("{kind:?}") };
        println!("{}", serde_json::to_string(&line).unwrap());
    }
    let mut years = [0; 4];
    println!("{} {years:?}", shelf.years(&mut years));
    println!("{:?}", shelf.books(Some("Sert")));
    println!("{:?}", shelf.close());
    Ok(())
}
