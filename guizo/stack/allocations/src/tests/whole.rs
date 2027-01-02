// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A program whose allocator counts, asked as its user asks it.

use crate::{at_most, count, try_at_most};
use std::hint::black_box;

#[test]
fn all_that_the_library_allocates_is_counted() {
    assert_eq!(at_most(0, || black_box(7)), 7);
    let (zeros, counts) = count(|| black_box(vec![0u8; 4096]));
    assert!(zeros.iter().all(|it| *it == 0));
    assert_eq!((counts.allocations, counts.bytes), (1, 4096));
    let text = at_most(2, || black_box(Box::new(5u64)).to_string());
    assert_eq!(text, "5");
    assert_eq!(try_at_most(0, || black_box(Box::new([1u8; 40]))).unwrap_err().first_over, Some(40));
}

#[test]
#[should_panic]
fn a_test_that_allocates_more_than_agreed_ends() {
    at_most(1, || black_box((Box::new(1u8), Box::new(2u8))));
}
