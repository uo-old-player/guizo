// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use memmap2::{Mmap, MmapMut, MmapOptions};
use std::fs::File;
use std::io::Write;

pub fn main() {
    let path = &crate::place("memmap2");
    let mut f = File::create(path).unwrap();
    for i in 0..1000 {
        writeln!(f, "line {i}").unwrap();
    }
    drop(f);
    let f = File::open(path).unwrap();
    let m = unsafe { Mmap::map(&f).unwrap() };
    println!("{} {:?}", m.len(), std::str::from_utf8(&m[..20]).unwrap());
    let part = unsafe { MmapOptions::new().offset(7).len(13).map(&f).unwrap() };
    println!("{:?}", &part[..]);
    let mut anon = MmapMut::map_anon(8192).unwrap();
    anon[..5].copy_from_slice(b"hello");
    let ro = anon.make_read_only().unwrap();
    println!("{:?} {}", &ro[..6], ro.len());
    let mut copy = unsafe { MmapOptions::new().map_copy(&f).unwrap() };
    copy[0] = b'L';
    println!("{} {}", copy[0], m[0]);
    std::fs::remove_file(path).unwrap();
}
