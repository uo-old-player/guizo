// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Writing an archive.

use std::collections::hash_map::RandomState;
use std::collections::HashSet;

use crate::{names, Error, Time};

/// The version of the format that a reader needs: 2.0, for folders and DEFLATE.
const VERSION: u16 = 20;
/// Written by a Unix system, so that the permissions count.
const MADE_BY: u16 = 3 << 8 | VERSION;

/// Makes an archive. The same calls give the same bytes: no clock and no name of a machine gets in.
#[derive(Debug)]
pub struct Writer {
    out: Vec<u8>,
    list: Vec<u8>,
    names: HashSet<String, RandomState>,
    date: u16,
    time: u16,
}

impl Default for Writer {
    fn default() -> Writer {
        Writer::new()
    }
}

impl Writer {
    pub fn new() -> Writer {
        // The first of January of 1980.
        Writer { out: Vec::new(), list: Vec::new(), names: HashSet::with_hasher(RandomState::new()), date: 0x21, time: 0 }
    }

    /// The time of the entries that are added after this. Odd seconds become even ones.
    pub fn set_time(&mut self, time: Time) -> Result<(), Error> {
        (self.date, self.time) = time.to_words().ok_or(Error::Time)?;
        Ok(())
    }

    /// Adds a file, compressed if that makes it smaller.
    pub fn add(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        let packed = compress::deflate(bytes);
        if packed.len() < bytes.len() { self.put(name, bytes, &packed, 8, 0o100_644) } else { self.store(name, bytes) }
    }

    /// Adds a file as it is. An EPUB asks for that in its first entry, `mimetype`, and a picture gets no smaller.
    pub fn store(&mut self, name: &str, bytes: &[u8]) -> Result<(), Error> {
        self.put(name, bytes, bytes, 0, 0o100_644)
    }

    /// Adds an empty folder, whose name ends in `/`. The folders of files need no entry.
    pub fn add_folder(&mut self, name: &str) -> Result<(), Error> {
        self.put(name, &[], &[], 0, 0o040_755)
    }

    fn put(&mut self, name: &str, bytes: &[u8], packed: &[u8], method: u16, mode: u32) -> Result<(), Error> {
        let is_folder = mode & 0o170_000 == 0o040_000;
        if !names::is_safe(name) || name.ends_with('/') != is_folder {
            return Err(Error::Name(name.to_string()));
        }
        let (Ok(name_size), Ok(size), Ok(packed_size), Ok(starts)) =
            (u16::try_from(name.len()), size_of(bytes.len()), size_of(packed.len()), size_of(self.out.len()))
        else {
            return Err(Error::TooLarge);
        };
        // The end can't say 65,535 entries: that number is the mark of Zip64.
        if self.names.len() >= usize::from(u16::MAX) - 1 {
            return Err(Error::TooLarge);
        }
        if !self.names.insert(name.trim_end_matches('/').to_string()) {
            return Err(Error::Twice(name.to_string()));
        }
        let mut both = Vec::new();
        word(&mut both, VERSION);
        // Bit 11 says that the name is UTF-8.
        word(&mut both, if name.is_ascii() { 0 } else { 0x800 });
        word(&mut both, method);
        word(&mut both, self.time);
        word(&mut both, self.date);
        long(&mut both, compress::crc32(bytes));
        long(&mut both, packed_size);
        long(&mut both, size);
        word(&mut both, name_size);
        // No extra field.
        word(&mut both, 0);

        self.out.extend_from_slice(b"PK\x03\x04");
        self.out.extend_from_slice(&both);
        self.out.extend_from_slice(name.as_bytes());
        self.out.extend_from_slice(packed);

        self.list.extend_from_slice(b"PK\x01\x02");
        word(&mut self.list, MADE_BY);
        self.list.extend_from_slice(&both);
        // No comment, the first disk, and bytes of any kind.
        self.list.extend_from_slice(&[0; 6]);
        // The 16 is the mark of a folder for Windows.
        long(&mut self.list, mode << 16 | if is_folder { 16 } else { 0 });
        long(&mut self.list, starts);
        self.list.extend_from_slice(name.as_bytes());
        Ok(())
    }

    /// The bytes of the archive.
    pub fn finish(mut self) -> Result<Vec<u8>, Error> {
        let (Ok(starts), Ok(size)) = (size_of(self.out.len()), size_of(self.list.len())) else {
            return Err(Error::TooLarge);
        };
        let count = self.names.len() as u16;
        self.out.append(&mut self.list);
        self.out.extend_from_slice(b"PK\x05\x06");
        long(&mut self.out, 0);
        word(&mut self.out, count);
        word(&mut self.out, count);
        long(&mut self.out, size);
        long(&mut self.out, starts);
        word(&mut self.out, 0);
        Ok(self.out)
    }
}

/// A size as the format has it. The largest number is the mark of Zip64.
fn size_of(size: usize) -> Result<u32, Error> {
    u32::try_from(size).ok().filter(|&size| size != u32::MAX).ok_or(Error::TooLarge)
}

fn word(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn long(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
