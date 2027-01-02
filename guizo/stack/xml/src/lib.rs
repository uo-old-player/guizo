// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `xml`: XML 1.0 with namespaces, read into a tree or piece by piece, and written.
//!
//! It reads what strangers send. There is no DTD: a document with `<!DOCTYPE` is refused with `What::Dtd`, so no entity
//! grows, and nothing opens another file or an address. What a document takes in memory grows with its length alone,
//! and `Limits` bounds how deep it goes and how many parts it has. No function panics on what it reads.
//!
//! A text may be in UTF-8, US-ASCII or ISO-8859-1, as its first line says. Comments and processing instructions are
//! checked and left out.

mod chars;
mod reader;
mod tree;
mod write;

pub use reader::{parse, parse_text, Event, Reader};
pub use tree::{Attribute, Element, Name, Node};
pub use write::write;

/// The deepest that a tree may go, whatever the limits say: to drop one takes stack for each level.
pub const DEEPEST: usize = 1000;

/// What a document may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// How many elements may stand one in the other. No more than `DEEPEST` count.
    pub depth: usize,
    /// How many elements, attributes and pieces of text there may be. Each takes up to some 200 bytes, and `<a/>` has
    /// only four.
    pub parts: usize,
}

impl Default for Limits {
    /// 100 levels and a million parts.
    fn default() -> Limits {
        Limits { depth: 100, parts: 1_000_000 }
    }
}

/// What is wrong with a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum What {
    /// It breaks a rule of XML. The text says which.
    Broken(&'static str),
    /// It has a document type, which is not read here.
    Dtd,
    /// It names an entity that is not one of the five of XML.
    Entity(String),
    /// It uses a prefix that it did not declare.
    Prefix(String),
    /// It is in this encoding, which is not read here.
    Encoding(String),
    /// It goes deeper than the limit.
    TooDeep,
    /// It has more parts than the limit.
    TooMany,
}

/// Why a document was refused, and where. Lines and columns start at 1, and a column counts characters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub what: What,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}, column {}: ", self.line, self.column)?;
        match &self.what {
            What::Broken(rule) => f.write_str(rule),
            What::Dtd => f.write_str("a document type, which is not read here"),
            What::Entity(name) => write!(f, "the entity {name:?}, which is not one of the five of XML"),
            What::Prefix(name) => write!(f, "the prefix {name:?} is not declared"),
            What::Encoding(name) => write!(f, "the encoding {name:?} is not read here"),
            What::TooDeep => f.write_str("elements deeper than the limit"),
            What::TooMany => f.write_str("more parts than the limit"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
