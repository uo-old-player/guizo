// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::PathBuf;

use crate::{Mmap, MmapMut, MmapOptions};

fn file(name: &str, content: &[u8]) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mmap-{}-{}", std::process::id(), name));
    fs::write(&path, content).unwrap();
    path
}

fn open(path: &PathBuf) -> File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn a_file_is_read_through_its_mapping() {
    let path = file("read", b"the bytes of a file");
    // SAFETY: the file is this test's own, and nothing changes it while it is mapped.
    let map = unsafe { Mmap::map(&File::open(&path).unwrap()) }.unwrap();
    assert_eq!(&map[..], b"the bytes of a file");
    fs::remove_file(&path).unwrap();
}

#[test]
fn what_is_written_and_flushed_is_read_by_another_way() {
    let path = file("write", b"0123456789");
    {
        // SAFETY: the file is this test's own, and only the mapping changes it.
        let mut map = unsafe { MmapMut::map_mut(&open(&path)) }.unwrap();
        map[0] = b'A';
        map[9] = b'Z';
        map.flush().unwrap();
        map.flush_async().unwrap();
        map.flush_range(5, 5).unwrap();
        assert_eq!(map.flush_range(5, 6).unwrap_err().kind(), io::ErrorKind::InvalidInput);
        assert_eq!(fs::read(&path).unwrap(), b"A12345678Z");
    }
    assert_eq!(fs::read(&path).unwrap(), b"A12345678Z");
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_part_of_a_file_starts_where_it_is_asked_to() {
    let mut content = vec![b'a'; 10000];
    content[5000] = b'x';
    let path = file("part", &content);
    let handle = File::open(&path).unwrap();
    // SAFETY: the file is this test's own, and nothing changes it while it is mapped.
    let map = unsafe { MmapOptions::new().offset(5000).len(3).map(&handle) }.unwrap();
    assert_eq!(&map[..], b"xaa");
    // SAFETY: the same file, which nothing changes.
    let rest = unsafe { MmapOptions::new().offset(9999).map(&handle) }.unwrap();
    assert_eq!(rest.len(), 1);
    // SAFETY: the same file, which nothing changes.
    let past = unsafe { MmapOptions::new().offset(10001).map(&handle) };
    assert!(past.is_err());
    fs::remove_file(&path).unwrap();
}

#[test]
fn a_private_copy_does_not_change_the_file() {
    let path = file("copy", b"kept");
    // SAFETY: the file is this test's own, and nothing changes it while it is mapped.
    let mut map = unsafe { MmapOptions::new().map_copy(&open(&path)) }.unwrap();
    map[0] = b'K';
    assert_eq!(&map[..], b"Kept");
    assert_eq!(fs::read(&path).unwrap(), b"kept");
    fs::remove_file(&path).unwrap();
}

#[test]
fn anonymous_memory_is_zeros_and_can_be_made_read_only_and_back() {
    let mut map = MmapMut::map_anon(100_000).unwrap();
    assert_eq!(map.len(), 100_000);
    assert!(map.iter().all(|&byte| byte == 0));
    map[99_999] = 7;
    let read = map.make_read_only().unwrap();
    assert_eq!(read[99_999], 7);
    let mut again = read.make_mut().unwrap();
    again[0] = 1;
    assert_eq!((again[0], again[99_999]), (1, 7));
}

#[test]
fn an_empty_file_maps_to_no_bytes_and_a_file_open_to_read_is_not_written() {
    let path = file("empty", b"");
    // SAFETY: the file is this test's own, and nothing changes it while it is mapped.
    let map = unsafe { Mmap::map(&File::open(&path).unwrap()) }.unwrap();
    assert!(map.is_empty());
    fs::write(&path, b"x").unwrap();
    // SAFETY: the file is this test's own.
    let refused = unsafe { MmapMut::map_mut(&File::open(&path).unwrap()) };
    assert_eq!(refused.err().map(|error| error.kind()), Some(io::ErrorKind::PermissionDenied));
    fs::remove_file(&path).unwrap();
}
