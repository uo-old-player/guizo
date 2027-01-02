// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use crate::{Archive, Error, Kind, Limits, Time, Writer};

const WIDE: Limits = Limits { entries: 1000, each: 1 << 20, total: 1 << 22 };

/// Three entries: `a.txt` compressed, `caf\u{e9}/` and `caf\u{e9}/b` stored.
fn small() -> Vec<u8> {
    let mut writer = Writer::new();
    writer.set_time(Time { year: 2026, month: 12, day: 31, hour: 23, minute: 59, second: 58 }).unwrap();
    writer.add("a.txt", &b"to be or not to be, ".repeat(20)).unwrap();
    writer.add_folder("café/").unwrap();
    writer.store("café/b", b"bytes").unwrap();
    writer.finish().unwrap()
}

/// Where `what` is for the `nth` time, from 0.
fn at(bytes: &[u8], what: &[u8], nth: usize) -> usize {
    (0..bytes.len()).filter(|&i| bytes[i..].starts_with(what)).nth(nth).unwrap()
}

/// The archive with other bytes at one place.
fn patched(bytes: &[u8], place: usize, with: &[u8]) -> Vec<u8> {
    let mut bytes = bytes.to_vec();
    bytes[place..place + with.len()].copy_from_slice(with);
    bytes
}

fn refused(bytes: &[u8]) -> Error {
    Archive::open(bytes, WIDE).unwrap_err()
}

#[test]
fn what_is_written_is_read() {
    let bytes = small();
    let archive = Archive::open(&bytes, WIDE).unwrap();
    let seen: Vec<_> = archive.entries().iter().map(|it| (it.name.as_str(), it.kind, it.size, it.permissions)).collect();
    assert_eq!(
        seen,
        [
            ("a.txt", Kind::File, 400, Some(0o644)),
            ("café/", Kind::Folder, 0, Some(0o755)),
            ("café/b", Kind::File, 5, Some(0o644)),
        ]
    );
    let first = archive.find("a.txt").unwrap();
    assert!(first.packed < 40);
    assert_eq!(first.modified, Some(Time { year: 2026, month: 12, day: 31, hour: 23, minute: 59, second: 58 }));
    assert_eq!(archive.read(first).unwrap(), b"to be or not to be, ".repeat(20));
    assert_eq!(archive.read(archive.find("café/b").unwrap()).unwrap(), b"bytes");
    assert_eq!(archive.read(archive.find("café/").unwrap()).unwrap(), b"");
    assert!(archive.find("b").is_none());
    assert_eq!(small(), bytes);
}

#[test]
fn an_empty_archive_is_one() {
    let bytes = Writer::new().finish().unwrap();
    assert_eq!(bytes.len(), 22);
    assert!(Archive::open(&bytes, WIDE).unwrap().entries().is_empty());
    assert_eq!(refused(b""), Error::NotAnArchive);
    assert_eq!(refused(b"not an archive, but longer than the end of one"), Error::NotAnArchive);
}

/// Written by `zipfile` of Python 3, on Windows, to a file that it could not go back in, with a comment: the sizes stand behind the
/// bytes. The name of the first entry was made `caf\x82` of code page 437 by hand.
const FROM_PYTHON: &[u8] = b"PK\x03\x04\x14\x00\x08\x00\x08\x00\x00\x00!\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x04\x00\x00\x00caf\x82\xcbH\xcd\xc9\xc9W\xc8@\x90\x00PK\x07\x08\x80\x88\xf9\xe5\x0a\x00\x00\x00\x11\x00\x00\x00PK\x01\x02\x14\x00\x14\x00\x08\x00\x08\x00\x00\x00!\x00\x80\x88\xf9\xe5\x0a\x00\x00\x00\x11\x00\x00\x00\x04\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x80\x01\x00\x00\x00\x00caf\x82PK\x05\x06\x00\x00\x00\x00\x01\x00\x01\x002\x00\x00\x00<\x00\x00\x00\x02\x00hi";

#[test]
fn an_archive_of_python_with_sizes_behind_the_bytes_is_read() {
    let archive = Archive::open(FROM_PYTHON, WIDE).unwrap();
    let entry = &archive.entries()[0];
    assert_eq!((entry.name.as_str(), entry.size, entry.permissions), ("café", 17, None));
    assert_eq!(archive.read(entry).unwrap(), b"hello hello hello");
}

#[test]
fn a_name_that_leads_out_is_refused_both_ways() {
    for name in
        ["../x", "a/../../x", "/etc/x", "a//x", "./x", "a/.", "..", "C:x", "a\\..\\x", "", "/", "a\nx", "a\0x", "a/../", "x\u{85}"]
    {
        assert_eq!(Writer::new().add(name, b"x"), Err(Error::Name(name.to_string())), "{name:?}");
        // The same name in an archive that somebody else wrote.
        let good = "a".repeat(name.len());
        if good.is_empty() {
            continue;
        }
        let mut writer = Writer::new();
        writer.store(&good, if name.ends_with('/') { b"" } else { b"x" }).unwrap();
        let bytes = writer.finish().unwrap();
        let bytes = patched(&bytes, 30, name.as_bytes());
        let mut bytes = patched(&bytes, at(&bytes, b"PK\x01\x02", 0) + 46, name.as_bytes());
        // It says that its name is UTF-8.
        let list = at(&bytes, b"PK\x01\x02", 0);
        bytes[list + 9] |= 8;
        bytes[7] |= 8;
        assert_eq!(refused(&bytes), Error::Name(name.to_string()), "{name:?}");
    }
    for name in ["...", "a..b", "..a/b", "a b/ç", "-x"] {
        assert_eq!(Writer::new().add(name, b"x"), Ok(()), "{name:?}");
    }
}

#[test]
fn two_entries_of_one_name_are_refused_both_ways() {
    let mut writer = Writer::new();
    writer.store("ab", b"1").unwrap();
    assert_eq!(writer.store("ab", b"2"), Err(Error::Twice("ab".to_string())));
    assert_eq!(writer.add_folder("ab/"), Err(Error::Twice("ab/".to_string())));
    writer.store("ac", b"2").unwrap();
    let bytes = writer.finish().unwrap();
    let bytes = patched(&bytes, at(&bytes, b"ac", 0), b"ab");
    let bytes = patched(&bytes, at(&bytes, b"ac", 0), b"ab");
    assert_eq!(refused(&bytes), Error::Twice("ab".to_string()));
}

#[test]
fn an_archive_that_says_two_things_is_refused() {
    let bytes = small();
    let list = at(&bytes, b"PK\x01\x02", 0);
    // Another name in front of the bytes, another size, another checksum and another method.
    assert_eq!(refused(&patched(&bytes, 30, b"b.txt")), Error::Invalid("an entry has two names"));
    assert_eq!(refused(&patched(&bytes, 22, &[1])), Error::Invalid("an entry has two sizes or two checksums"));
    assert_eq!(refused(&patched(&bytes, 14, &[!bytes[14]])), Error::Invalid("an entry has two sizes or two checksums"));
    assert_eq!(refused(&patched(&bytes, 8, &[0])), Error::Invalid("an entry has two kinds"));
    assert_eq!(refused(&patched(&bytes, list + 42, &[1])), Error::Invalid("an entry is not where the list says"));
    assert_eq!(refused(&patched(&bytes, bytes.len() - 6, &[0])), Error::Invalid("the list is not where the end says"));
    let third = at(&bytes, b"PK\x01\x02", 2);
    assert_eq!(refused(&patched(&bytes, third, b"PK\x01\x03")), Error::Invalid("the list has something else than an entry"));
    // The end says two entries of three.
    let end = at(&bytes, b"PK\x05\x06", 0);
    assert_eq!(refused(&patched(&bytes, end + 8, &[2, 0, 2])), Error::Invalid("the list has another size than the end says"));
    // Bytes in front of the archive, and behind it.
    assert_eq!(refused(&[b"x", &bytes[..]].concat()), Error::Invalid("the list is not where the end says"));
    assert_eq!(refused(&[&bytes[..], b"x"].concat()), Error::NotAnArchive);
}

#[test]
fn what_is_not_read_here_says_so() {
    let bytes = small();
    let list = at(&bytes, b"PK\x01\x02", 0);
    let end = at(&bytes, b"PK\x05\x06", 0);
    assert_eq!(refused(&patched(&bytes, list + 8, &[1])), Error::Unsupported("encryption"));
    assert_eq!(refused(&patched(&bytes, list + 10, &[12])), Error::Unsupported("another compression than DEFLATE"));
    assert_eq!(refused(&patched(&bytes, list + 24, &[255; 4])), Error::Unsupported("Zip64"));
    assert_eq!(refused(&patched(&bytes, end + 8, &[255; 4])), Error::Unsupported("Zip64"));
    assert_eq!(refused(&patched(&bytes, end + 4, &[1])), Error::Unsupported("more than one part"));
}

#[test]
fn the_limits_hold_before_anything_is_unpacked() {
    let mut writer = Writer::new();
    for name in ["a", "b", "c"] {
        writer.add(name, &vec![0; 1 << 20]).unwrap();
    }
    let bytes = writer.finish().unwrap();
    // Three megabytes in less than four kilobytes.
    assert!(bytes.len() < 4000, "{}", bytes.len());
    let exact = Limits { entries: 3, each: 1 << 20, total: 3 << 20 };
    assert_eq!(Archive::open(&bytes, exact).unwrap().entries().len(), 3);
    for limits in [Limits { entries: 2, ..exact }, Limits { each: (1 << 20) - 1, ..exact }, Limits { total: (3 << 20) - 1, ..exact }] {
        assert_eq!(Archive::open(&bytes, limits).unwrap_err(), Error::TooLarge);
    }
}

#[test]
fn an_entry_larger_than_it_says_stops_at_that_size() {
    let mut writer = Writer::new();
    writer.add("a", &vec![0; 1 << 20]).unwrap();
    let bytes = writer.finish().unwrap();
    let list = at(&bytes, b"PK\x01\x02", 0);
    // Both places say 16 bytes, and then 16 MB.
    for size in [16u32, 16 << 20] {
        let lie = patched(&patched(&bytes, 22, &size.to_le_bytes()), list + 24, &size.to_le_bytes());
        let archive = Archive::open(&lie, Limits { each: 1 << 25, total: 1 << 25, ..WIDE }).unwrap();
        assert_eq!(archive.read(&archive.entries()[0]), Err(Error::Damaged));
    }
}

#[test]
fn entries_that_share_bytes_are_refused() {
    // Two entries of the list lead to one place, with one name in front of the bytes, so the names differ in the list
    // only by what the check of names would miss: here the second is moved to the middle of the first.
    let mut inner = Writer::new();
    inner.store("b", b"x").unwrap();
    let inner = inner.finish().unwrap();
    let mut writer = Writer::new();
    writer.store("a", &inner[..32]).unwrap();
    writer.store("b", b"x").unwrap();
    let bytes = writer.finish().unwrap();
    assert!(Archive::open(&bytes, WIDE).is_ok());
    let second = at(&bytes, b"PK\x01\x02", 1);
    assert_eq!(refused(&patched(&bytes, second + 42, &31u32.to_le_bytes())), Error::Invalid("two entries share bytes"));
}

#[test]
fn a_changed_or_cut_archive_never_ends_the_program() {
    let bytes = small();
    let mut read = 0;
    for place in 0..bytes.len() {
        assert!(Archive::open(&bytes[..place], WIDE).is_err());
        for with in [0, 1, 0x7f, 0x80, 0xff, !bytes[place], bytes[place] ^ 8] {
            let changed = patched(&bytes, place, &[with]);
            if let Ok(archive) = Archive::open(&changed, WIDE) {
                for entry in archive.entries() {
                    read += archive.read(entry).map_or(0, |it| it.len());
                }
            }
        }
    }
    assert!(read > 0);
    // An entry of another archive.
    let mut writer = Writer::new();
    writer.store("long", &[7; 5000]).unwrap();
    let other = writer.finish().unwrap();
    let other = Archive::open(&other, WIDE).unwrap();
    assert_eq!(Archive::open(&bytes, WIDE).unwrap().read(&other.entries()[0]), Err(Error::Damaged));
}

#[test]
fn a_time_that_no_clock_shows_is_none() {
    let mut writer = Writer::new();
    for time in [Time { year: 1979, ..Time::FIRST }, Time { month: 13, ..Time::FIRST }, Time { hour: 24, ..Time::FIRST }] {
        assert_eq!(writer.set_time(time), Err(Error::Time));
    }
    writer.store("a", b"x").unwrap();
    let bytes = writer.finish().unwrap();
    assert_eq!(Archive::open(&bytes, WIDE).unwrap().entries()[0].modified, Some(Time::FIRST));
    let list = at(&bytes, b"PK\x01\x02", 0);
    let bytes = patched(&bytes, list + 12, &[0; 4]);
    assert_eq!(Archive::open(&bytes, WIDE).unwrap().entries()[0].modified, None);
}
