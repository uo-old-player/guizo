// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The records that a read of an `inotify` descriptor gives.

/// The bytes before the name: the watch, the mask, the cookie and the length, four each.
const HEADER: usize = 16;

/// One `struct inotify_event`, as the bytes have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record<'a> {
    /// The number of the watch, or -1 when events were lost.
    pub watch: i32,
    /// What happened, in the bits of `inotify(7)`.
    pub mask: u32,
    /// The number that the two records of one move share, and 0 in the others.
    pub cookie: u32,
    /// The name in the folder, without the zeros that fill it. It is empty when the record is about
    /// the folder itself.
    pub name: &'a [u8],
}

/// The bytes end in the middle of a record, or the name of one has no end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CutShort {
    /// Where the record that is cut begins.
    pub at: usize,
}

fn word(bytes: &[u8], at: usize) -> [u8; 4] {
    [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
}

/// The records in `bytes`, which are what one read gave, or nothing if one of them is cut short.
pub fn records<'a>(bytes: &'a [u8]) -> Result<Vec<Record<'a>>, CutShort> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &bytes[at..];
        if rest.len() < HEADER {
            return Err(CutShort { at });
        }
        let length = u32::from_ne_bytes(word(rest, 12)) as usize;
        if length > rest.len() - HEADER {
            return Err(CutShort { at });
        }
        let field = &rest[HEADER..HEADER + length];
        let mut end = 0;
        while end < field.len() && field[end] != 0 {
            end += 1;
        }
        // Linux ends each name with a zero, so a field without one is not whole.
        if length > 0 && end == length {
            return Err(CutShort { at });
        }
        found.push(Record {
            watch: i32::from_ne_bytes(word(rest, 0)),
            mask: u32::from_ne_bytes(word(rest, 4)),
            cookie: u32::from_ne_bytes(word(rest, 8)),
            name: &field[..end],
        });
        at += HEADER + length;
    }
    Ok(found)
}
