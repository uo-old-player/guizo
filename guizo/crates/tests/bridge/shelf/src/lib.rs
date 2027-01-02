// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Books in a table of SQLite. This is the only crate of the project that `rustc` builds in both cases.

use rusqlite::{Connection, params};

/// A book.
#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub title: String,
    pub year: Option<i32>,
    pub kind: Kind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind {
    #[default]
    Prose,
    Verse {
        lines: u32,
    },
    Other(char, f64),
}

/// Why a shelf said no.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    Taken { title: String },
    Sqlite(String),
}

/// The shelf itself. Only this crate sees the connection.
#[derive(Debug)]
pub struct Shelf {
    base: Connection,
}

/// How many books fit.
pub const MOST: usize = 3;

/// The version of SQLite.
pub fn version() -> String {
    rusqlite::version().to_owned()
}

pub fn sum(numbers: &[f64], twice: bool) -> f64 {
    numbers.iter().sum::<f64>() * if twice { 2.0 } else { 1.0 }
}

pub fn swap(pair: (u8, String)) -> (String, u8) {
    (pair.1, pair.0)
}

fn said(why: rusqlite::Error) -> Trouble {
    Trouble::Sqlite(why.to_string())
}

impl Kind {
    fn code(self) -> (i64, f64) {
        match self {
            Kind::Prose => (-1, 0.0),
            Kind::Verse { lines } => (-2, f64::from(lines)),
            Kind::Other(sign, value) => (i64::from(u32::from(sign)), value),
        }
    }

    fn read(code: i64, value: f64) -> Kind {
        match code {
            -1 => Kind::Prose,
            -2 => Kind::Verse { lines: value as u32 },
            _ => Kind::Other(char::from_u32(code as u32).unwrap(), value),
        }
    }
}

impl Shelf {
    /// Opens a shelf in memory, with room for `most` books.
    pub fn open(name: &str, most: usize) -> Result<Self, Trouble> {
        if most > MOST {
            return Err(Trouble::Sqlite(format!("{name} is too large: {most}")));
        }
        let base = Connection::open_in_memory().map_err(said)?;
        base.execute_batch("CREATE TABLE book (title TEXT PRIMARY KEY, year INTEGER, code INTEGER, value REAL)")
            .map_err(said)?;
        Ok(Shelf { base })
    }

    pub fn add(&mut self, book: &Book) -> Result<u64, Trouble> {
        let (code, value) = book.kind.code();
        match self.base.execute("INSERT INTO book VALUES (?1, ?2, ?3, ?4)", params![book.title, book.year, code, value]) {
            Ok(_) => Ok(self.base.last_insert_rowid() as u64),
            Err(rusqlite::Error::SqliteFailure(..)) => Err(Trouble::Taken { title: book.title.clone() }),
            Err(why) => Err(said(why)),
        }
    }

    pub fn add_all(&mut self, books: &[Book]) -> usize {
        books.iter().filter(|book| self.add(book).is_ok()).count()
    }

    /// The books in order, or the ones that have a text in the title.
    pub fn books(&self, with: Option<&str>) -> Vec<Book> {
        let mut found = self
            .base
            .prepare("SELECT title, year, code, value FROM book WHERE instr(title, ?1) OR ?1 = '' ORDER BY title")
            .unwrap();
        let rows = found
            .query_map([with.unwrap_or("")], |row| {
                Ok(Book { title: row.get(0)?, year: row.get(1)?, kind: Kind::read(row.get(2)?, row.get(3)?) })
            })
            .unwrap();
        rows.map(Result::unwrap).collect()
    }

    /// Fills `years` with the years that it knows, and says how many there are.
    pub fn years(&self, years: &mut [i32]) -> usize {
        let known: Vec<i32> = self.books(None).iter().filter_map(|book| book.year).collect();
        for (to, year) in years.iter_mut().zip(&known) {
            *to = *year;
        }
        known.len()
    }

    /// Takes the shelf down, and gives what was on it.
    pub fn close(self) -> Vec<String> {
        self.books(None).into_iter().map(|book| book.title).collect()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_table_is_there() {
        assert!(super::Shelf::open("own", 1).unwrap().books(None).is_empty());
    }
}
