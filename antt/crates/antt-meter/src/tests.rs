// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Tests that stay where a correction is taken out of `lib.rs`, so that they can show its fault.

use super::{kib_after_in, opened};
use std::io::Read;
use std::time::Duration;

fn resident_of(text: impl Read) -> Option<u64> {
    kib_after_in(text, b"VmRSS:")?.checked_mul(1024)
}

#[test]
fn a_group_still_limits_memory_without_readable_statistics() {
    let root = std::env::temp_dir().join(format!("antt-meter-stat-{}", std::process::id()));
    std::fs::create_dir(&root).expect("a folder");
    std::fs::write(root.join("memory.max"), "1000\n").expect("written");
    std::fs::write(root.join("memory.current"), "900\n").expect("written");
    let left = |least| opened("0::/\n", &root)[0].leaves(least, Duration::ZERO);
    let missing = (left(700), left(50));
    // A directory opens on Linux but cannot be read as a file, even as root.
    std::fs::create_dir(root.join("memory.stat")).expect("a folder");
    let unreadable = left(700);
    std::fs::write(root.join("memory.current"), "1000\n").expect("written");
    let full = left(700);
    std::fs::remove_dir_all(&root).expect("removed");
    assert_eq!(missing, (100, 50));
    assert_eq!(unreadable, 100);
    assert_eq!(full, 0);
}

/// Says its text `chunk` bytes at a time, and is interrupted once before it says any.
struct Drip<'a> {
    text: &'a [u8],
    chunk: usize,
    interrupted: bool,
}

impl Read for Drip<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        if !self.interrupted {
            self.interrupted = true;
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let n = self.chunk.min(into.len()).min(self.text.len());
        into[..n].copy_from_slice(&self.text[..n]);
        self.text = &self.text[n..];
        Ok(n)
    }
}

#[test]
fn a_number_is_found_past_a_line_longer_than_the_buffer() {
    // A `Groups:` line of some thousands of groups, as a process in several hundred
    // supplementary groups is given, with `VmRSS:` well past the first bufferful.
    let mut text = String::from("Name:\tantt\nGroups:");
    for group in 0..3000 {
        text.push_str(&format!(" {group}"));
    }
    text.push_str("\nVmHWM:\t9999 kB\nVmRSS:\t   1234 kB\nVmRSS: 5 kB\n");
    assert!(text.find("VmRSS:").is_some_and(|at| at > 8192));
    assert_eq!(resident_of(text.as_bytes()), Some(1234 * 1024));
}

#[test]
fn a_number_is_found_however_the_reads_fall() {
    // Every fall of the reads: the key and its digits straddle them all at a byte at a time.
    let text = b"Name:\tantt\nRssVmRSS: 7 kB\nVmRSS:\t1234 kB\n";
    for chunk in [1, 2, 3, 7, 4096] {
        let drip = Drip {
            text,
            chunk,
            interrupted: false,
        };
        assert_eq!(resident_of(drip), Some(1234 * 1024), "chunk {chunk}");
    }
    assert_eq!(resident_of(&b"VmRSS:\t1234"[..]), Some(1234 * 1024));
    assert_eq!(resident_of(&b"Name:\tantt\nVmHWM:\t9 kB\n"[..]), None);
    assert_eq!(resident_of(&b"VmRSS: kB\n"[..]), None);
    assert_eq!(resident_of(&b"VmRSS: 99999999999999999999999 kB"[..]), None);
}
