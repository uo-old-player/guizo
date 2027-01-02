// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `zip`: archives in ZIP, read from bytes and written to bytes. Office documents, EPUB books and many downloads are
//! such archives. The compression is that of `compress`.
//!
//! An archive of a stranger can lie. `Archive::open` refuses the whole of it when
//! - a name leads out of the folder that it is unpacked in: `..`, `/etc/x`, `C:x`, `a\b`, or a name with a control
//!   character;
//! - two entries have one name, or share bytes, or an entry has another name in front of its bytes than in the list;
//! - the sizes that it declares are over the limits that the caller gives.
//!
//! `Archive::read` then refuses an entry that is not of the size and the CRC-32 that it declares, and stops at that
//! size, so what an archive takes in memory is never more than the limits. No function panics on what it reads.
//!
//! Not here: encryption, other methods than stored and DEFLATE, archives in parts, and Zip64, which is for those over
//! 4 GB or 65,535 entries. Each is `Error::Unsupported`.

mod names;
mod read;
mod write;

pub use read::{Archive, Entry, Kind};
pub use write::Writer;

/// What an archive may declare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most entries.
    pub entries: usize,
    /// The most bytes of one entry, unpacked.
    pub each: usize,
    /// The most bytes of all entries together, unpacked.
    pub total: usize,
}

/// When an entry was last changed, by a clock on the wall: ZIP names no time zone. The seconds are even.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Time {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

impl Time {
    /// The first time that ZIP can say, which is what `Writer` writes unless it is told another.
    pub const FIRST: Time = Time { year: 1980, month: 1, day: 1, hour: 0, minute: 0, second: 0 };

    fn is_possible(&self) -> bool {
        (1980..=2107).contains(&self.year)
            && (1..=12).contains(&self.month)
            && (1..=31).contains(&self.day)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
    }

    fn from_words(date: u16, time: u16) -> Option<Time> {
        let read = Time {
            year: 1980 + (date >> 9),
            month: (date >> 5 & 15) as u8,
            day: (date & 31) as u8,
            hour: (time >> 11) as u8,
            minute: (time >> 5 & 63) as u8,
            second: (time & 31) as u8 * 2,
        };
        read.is_possible().then_some(read)
    }

    fn to_words(self) -> Option<(u16, u16)> {
        self.is_possible().then(|| {
            (
                (self.year - 1980) << 9 | u16::from(self.month) << 5 | u16::from(self.day),
                u16::from(self.hour) << 11 | u16::from(self.minute) << 5 | u16::from(self.second / 2),
            )
        })
    }
}

/// Why an archive could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The bytes do not end as an archive does. It may be cut short, or another kind of file.
    NotAnArchive,
    /// The parts of the archive do not fit together. The text says which.
    Invalid(&'static str),
    /// A part of the format that is not read here.
    Unsupported(&'static str),
    /// A name that leads out of the folder, or that a system could take for something else.
    Name(String),
    /// Two entries have this name.
    Twice(String),
    /// The archive declares more than the limits allow, or is larger than ZIP can say.
    TooLarge,
    /// The bytes of the entry are damaged, or are not of the size that it declares.
    Damaged,
    /// A time before 1980, after 2107 or on no calendar.
    Time,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NotAnArchive => f.write_str("not a ZIP archive, or one that is cut short"),
            Error::Invalid(what) => write!(f, "a broken ZIP archive: {what}"),
            Error::Unsupported(what) => write!(f, "a ZIP archive with {what}, which is not read here"),
            Error::Name(name) => write!(f, "an unsafe name in a ZIP archive: {name:?}"),
            Error::Twice(name) => write!(f, "two entries of a ZIP archive are named {name:?}"),
            Error::TooLarge => f.write_str("a ZIP archive over the limits"),
            Error::Damaged => f.write_str("a damaged entry in a ZIP archive"),
            Error::Time => f.write_str("a time that ZIP can't say"),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
