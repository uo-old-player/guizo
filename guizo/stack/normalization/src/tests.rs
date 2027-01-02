// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Tests of the Guizo project for what it took from https://github.com/unicode-rs/unicode-normalization, commit
// 5a69b3bafb625caccdec7871a42bed0d9a6604d1.

use crate::*;

/// guizo/ci/stack.sh runs the tests from guizo/stack.
const SUITE: &str = "normalization/data/NormalizationTest.txt";

fn suite() -> String {
    std::fs::read_to_string(SUITE).expect("run the tests from guizo/stack")
}

/// The text of a column, which has the code points in hexadecimal.
fn text(column: &str) -> String {
    column.split(' ').map(|code| char::from_u32(u32::from_str_radix(code, 16).unwrap()).unwrap()).collect()
}

fn check(c1: &str, c2: &str, c3: &str, c4: &str, c5: &str, line: &str) {
    for source in [c1, c2, c3] {
        assert_eq!(nfc(source).as_str(), c2, "NFC, {}", line);
        assert_eq!(nfd(source).as_str(), c3, "NFD, {}", line);
    }
    for source in [c4, c5] {
        assert_eq!(nfc(source).as_str(), c4, "NFC, {}", line);
        assert_eq!(nfd(source).as_str(), c5, "NFD, {}", line);
    }
    for source in [c1, c2, c3, c4, c5] {
        assert_eq!(nfkc(source).as_str(), c4, "NFKC, {}", line);
        assert_eq!(nfkd(source).as_str(), c5, "NFKD, {}", line);
        assert_eq!(is_nfc(source), nfc(source).as_str() == source, "is_nfc, {}", line);
        assert_eq!(is_nfd(source), nfd(source).as_str() == source, "is_nfd, {}", line);
        assert_eq!(is_nfkc(source), nfkc(source).as_str() == source, "is_nfkc, {}", line);
        assert_eq!(is_nfkd(source), nfkd(source).as_str() == source, "is_nfkd, {}", line);
    }
}

/// Checks each line of one part of the file, and says how many there were.
fn part(name: &str) -> usize {
    let suite = suite();
    let mut inside = false;
    let mut checked = 0;
    for line in suite.lines() {
        if line.starts_with('@') {
            inside = line.starts_with(name);
        } else if inside && !line.starts_with('#') {
            let columns: Vec<String> = line.split(';').take(5).map(text).collect();
            check(&columns[0], &columns[1], &columns[2], &columns[3], &columns[4], line);
            checked += 1;
        }
    }
    checked
}

#[test]
fn the_specific_cases() {
    assert!(part("@Part0 ") > 0);
}

#[test]
fn each_character_of_the_file() {
    assert!(part("@Part1 ") > 0);
}

#[test]
fn the_canonical_order() {
    assert!(part("@Part2 ") > 0);
}

#[test]
fn the_other_parts() {
    assert!(part("@Part3 ") > 0);
    assert!(part("@Part4 ") > 0);
    assert!(part("@Part5 ") > 0);
}

/// The second rule of the file: a character that part 1 does not list is its own form, all four.
fn unlisted(from: u32, to: u32) {
    let suite = suite();
    let mut listed = vec![false; 0x110000];
    let mut inside = false;
    for line in suite.lines() {
        if line.starts_with('@') {
            inside = line.starts_with("@Part1 ");
        } else if inside && !line.starts_with('#') {
            let source = text(line.split(';').next().unwrap());
            listed[source.chars().next().unwrap() as usize] = true;
        }
    }
    for code in from..to {
        let Some(c) = char::from_u32(code) else { continue };
        if listed[code as usize] {
            continue;
        }
        let source = c.to_string();
        assert!(nfc(&source) == source && nfd(&source) == source, "U+{:04X}", code);
        assert!(nfkc(&source) == source && nfkd(&source) == source, "U+{:04X}", code);
    }
}

#[test]
fn the_unlisted_characters_of_the_first_plane() {
    unlisted(0, 0x10000);
}

#[test]
fn the_unlisted_characters_of_planes_1_to_3() {
    unlisted(0x10000, 0x40000);
}

#[test]
fn the_unlisted_characters_of_planes_4_to_8() {
    unlisted(0x40000, 0x90000);
}

#[test]
fn the_unlisted_characters_of_planes_9_to_16() {
    unlisted(0x90000, 0x110000);
}

#[test]
fn the_version_is_that_of_the_file_and_of_the_library() {
    assert_eq!(UNICODE_VERSION, (17, 0, 0));
    assert!(suite().starts_with("# NormalizationTest-17.0.0.txt"));
}

#[test]
fn two_ways_to_write_one_word() {
    assert_eq!(nfc("cafe\u{301}").as_str(), "caf\u{e9}");
    assert_eq!(nfd("caf\u{e9}").as_str(), "cafe\u{301}");
    assert_eq!(nfkc("\u{fb01}le").as_str(), "file");
    assert!(!is_nfc("cafe\u{301}"));
    assert!(is_nfd("cafe\u{301}"));
    assert_eq!(nfc("").as_str(), "");
}

#[test]
fn a_long_run_of_marks_is_put_in_order() {
    let mut given = String::from("a");
    let mut wanted = String::from("a");
    for _ in 0..100 {
        given.push_str("\u{301}\u{316}");
    }
    for mark in ['\u{316}', '\u{301}'] {
        for _ in 0..100 {
            wanted.push(mark);
        }
    }
    assert_eq!(nfd(&given), wanted);
}
