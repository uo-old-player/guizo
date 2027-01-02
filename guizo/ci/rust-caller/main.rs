// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A program in Rust that calls a library made with Guizo. `guizo/ci/rust-caller.sh` builds and runs it.

use std::thread;

unsafe extern "C" {
    safe fn triangle(count: u64) -> u64;
    safe fn root_on_a_thread(value: u64) -> u64;
    fn word_count(text: *const u8, length: usize) -> usize;
}

fn words(text: &[u8]) -> usize {
    // SAFETY: the pointer and the length are those of a slice that lives for the call.
    unsafe { word_count(text.as_ptr(), text.len()) }
}

#[test]
fn a_program_in_rust_calls_a_library_made_with_guizo() {
    assert_eq!(triangle(100), 5050);
    assert_eq!(root_on_a_thread(49), 7);
    assert_eq!(words(b"one two  three\n"), 3);
    assert_eq!(words(&[0xff, b' ', b'a']), 0);
    // The threads are those of `std` of Rust, and each one allocates in the library.
    let callers: Vec<_> = (0..8).map(|_| thread::spawn(|| (0..500).all(|n| triangle(n) == n * (n + 1) / 2))).collect();
    assert!(callers.into_iter().all(|caller| caller.join().unwrap()));
}
