// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Reading an archive.

use std::collections::hash_map::RandomState;
use std::collections::HashSet;

use crate::{names, Error, Limits, Time};

const END: &[u8] = b"PK\x05\x06";
const END_SIZE: usize = 22;
const LISTED: &[u8] = b"PK\x01\x02";
const LISTED_SIZE: usize = 46;
const LOCAL: &[u8] = b"PK\x03\x04";
const LOCAL_SIZE: usize = 30;

/// What an entry is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    /// A symbolic link of Unix, whose bytes are the path that it leads to. That path was not looked at: make no link
    /// of it unless you did, because a later entry could be written through it.
    Link,
}

/// An entry of an archive, as its list declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// A path with `/` between its parts, below the folder that it is unpacked in. That of a folder ends in `/`.
    pub name: String,
    pub kind: Kind,
    /// The bytes that `read` gives.
    pub size: usize,
    /// The bytes that it takes in the archive.
    pub packed: usize,
    /// Nothing if the archive has a time that no clock shows.
    pub modified: Option<Time>,
    /// The nine bits of the permissions, if a Unix system wrote the archive.
    pub permissions: Option<u16>,
    crc: u32,
    is_deflated: bool,
    /// Where its bytes begin.
    begins: usize,
}

/// An archive whose list was read and compared with its parts.
#[derive(Clone, Debug)]
pub struct Archive<'a> {
    bytes: &'a [u8],
    entries: Vec<Entry>,
}

/// `size` bytes from `at` on, if they are all there.
fn part(bytes: &[u8], at: usize, size: usize) -> Option<&[u8]> {
    bytes.get(at..at.checked_add(size)?)
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn size_at(bytes: &[u8], at: usize) -> usize {
    u32_at(bytes, at) as usize
}

/// Where the record at the end is: the last one whose comment ends where the bytes end.
fn find_end(bytes: &[u8]) -> Option<usize> {
    let last = bytes.len().checked_sub(END_SIZE)?;
    let first = last.saturating_sub(usize::from(u16::MAX));
    (first..=last).rev().find(|&at| bytes[at..].starts_with(END) && at + END_SIZE + usize::from(u16_at(bytes, at + 20)) == bytes.len())
}

impl<'a> Archive<'a> {
    /// Reads the list of an archive, and compares each entry with what stands in front of its bytes. Nothing is
    /// unpacked yet.
    pub fn open(bytes: &'a [u8], limits: Limits) -> Result<Archive<'a>, Error> {
        let end = find_end(bytes).ok_or(Error::NotAnArchive)?;
        let record = &bytes[end..];
        let (count, list_size, list) = (usize::from(u16_at(record, 10)), size_at(record, 12), size_at(record, 16));
        if count == 0xffff || list_size == 0xffff_ffff || list == 0xffff_ffff {
            return Err(Error::Unsupported("Zip64"));
        }
        if u32_at(record, 4) != 0 || usize::from(u16_at(record, 8)) != count {
            return Err(Error::Unsupported("more than one part"));
        }
        if list.checked_add(list_size) != Some(end) {
            return Err(Error::Invalid("the list is not where the end says"));
        }
        if count > limits.entries {
            return Err(Error::TooLarge);
        }
        let mut entries = Vec::new();
        let mut names = HashSet::with_hasher(RandomState::new());
        let mut spans = Vec::new();
        let mut left = limits.total;
        let mut at = list;
        for _ in 0..count {
            let (entry, starts, next) = read_entry(&bytes[..end], at, list)?;
            if !names::is_safe(&entry.name) {
                return Err(Error::Name(entry.name));
            }
            // `a` and `a/` would be a file and a folder at one place.
            if !names.insert(entry.name.trim_end_matches('/').to_string()) {
                return Err(Error::Twice(entry.name));
            }
            left = left.checked_sub(entry.size).filter(|_| entry.size <= limits.each).ok_or(Error::TooLarge)?;
            spans.push((starts, entry.begins + entry.packed));
            entries.push(entry);
            at = next;
        }
        if at != end {
            return Err(Error::Invalid("the list has another size than the end says"));
        }
        // Entries that share bytes make a small archive that unpacks to a huge one.
        spans.sort_unstable();
        if spans.windows(2).any(|pair| pair[1].0 < pair[0].1) {
            return Err(Error::Invalid("two entries share bytes"));
        }
        Ok(Archive { bytes, entries })
    }

    /// The entries, in the order of the list.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entry with this name.
    pub fn find(&self, name: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    /// The bytes of an entry of this archive, unpacked and compared with its size and its CRC-32.
    pub fn read(&self, entry: &Entry) -> Result<Vec<u8>, Error> {
        // An entry of another archive ends here, or in the comparison below.
        let packed = part(self.bytes, entry.begins, entry.packed).ok_or(Error::Damaged)?;
        let bytes = if entry.is_deflated {
            compress::inflate(packed, entry.size).map_err(|_| Error::Damaged)?
        } else {
            packed.to_vec()
        };
        if bytes.len() != entry.size || compress::crc32(&bytes) != entry.crc {
            return Err(Error::Damaged);
        }
        Ok(bytes)
    }
}

/// The entry that the list has at `at`, where its part of the archive starts, and where the next one is listed. The
/// parts of the entries end where the list starts.
fn read_entry(bytes: &[u8], at: usize, list: usize) -> Result<(Entry, usize, usize), Error> {
    let cut = Error::Invalid("the list is cut short");
    let head = part(bytes, at, LISTED_SIZE).ok_or(cut.clone())?;
    if !head.starts_with(LISTED) {
        return Err(Error::Invalid("the list has something else than an entry"));
    }
    let (flags, method) = (u16_at(head, 8), u16_at(head, 10));
    let (packed, size) = (size_at(head, 20), size_at(head, 24));
    let (name_size, extra_size, comment_size) =
        (usize::from(u16_at(head, 28)), usize::from(u16_at(head, 30)), usize::from(u16_at(head, 32)));
    let starts = size_at(head, 42);
    let name = part(bytes, at + LISTED_SIZE, name_size).ok_or(cut.clone())?;
    let next = at + LISTED_SIZE + name_size + extra_size + comment_size;
    if next > bytes.len() {
        return Err(cut);
    }
    if flags & 0x2041 != 0 {
        return Err(Error::Unsupported("encryption"));
    }
    if packed == 0xffff_ffff || size == 0xffff_ffff || starts == 0xffff_ffff {
        return Err(Error::Unsupported("Zip64"));
    }
    if method != 0 && method != 8 {
        return Err(Error::Unsupported("another compression than DEFLATE"));
    }
    if method == 0 && packed != size {
        return Err(Error::Invalid("a stored entry has two sizes"));
    }

    // What stands in front of the bytes has to say the same, or another program would unpack something else.
    let local = part(&bytes[..list], starts, LOCAL_SIZE).filter(|it| it.starts_with(LOCAL)).ok_or(Error::Invalid("an entry is not where the list says"))?;
    let local_name = usize::from(u16_at(local, 26));
    if part(&bytes[..list], starts + LOCAL_SIZE, local_name) != Some(name) {
        return Err(Error::Invalid("an entry has two names"));
    }
    if u16_at(local, 8) != method || (u16_at(local, 6) ^ flags) & 0x2041 != 0 {
        return Err(Error::Invalid("an entry has two kinds"));
    }
    // Bit 3 says that the sizes stand behind the bytes, because they were not known before. 0xffffffff is that of a
    // writer that kept room for Zip64 and did not need it.
    let told = [(14, u32_at(head, 16)), (18, packed as u32), (22, size as u32)];
    if flags & 8 == 0 && told.iter().any(|&(place, value)| ![value, 0xffff_ffff].contains(&u32_at(local, place))) {
        return Err(Error::Invalid("an entry has two sizes or two checksums"));
    }
    let begins = starts + LOCAL_SIZE + local_name + usize::from(u16_at(local, 28));
    if begins + packed > list {
        return Err(Error::Invalid("an entry reaches into the list"));
    }

    let name = names::decode(name, flags & 0x800 != 0).ok_or(Error::Invalid("a name that is not UTF-8"))?;
    // The system that wrote it, 3 for Unix, says what the outer attributes mean.
    let mode = (head[5] == 3).then(|| (u32_at(head, 38) >> 16) as u16).filter(|&mode| mode != 0);
    let kind = match mode.map(|mode| mode & 0o170_000) {
        _ if name.ends_with('/') => Kind::Folder,
        Some(0o120_000) => Kind::Link,
        _ => Kind::File,
    };
    if kind == Kind::Folder && size != 0 {
        return Err(Error::Invalid("a folder has bytes"));
    }
    let entry = Entry {
        name,
        kind,
        size,
        packed,
        modified: Time::from_words(u16_at(head, 14), u16_at(head, 12)),
        permissions: mode.map(|mode| mode & 0o777),
        crc: u32_at(head, 16),
        is_deflated: method == 8,
        begins,
    };
    Ok((entry, starts, next))
}
