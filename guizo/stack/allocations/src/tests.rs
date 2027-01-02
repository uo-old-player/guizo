// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The program that runs these tests with Guizo has the default allocator. So the tests that both compilers run ask
//! [`run`] and [`hold`], which don't look at whose allocator it is, about memory that names [`Counting`] itself.
//! Whole programs are asked in [`whole`], with rustc, and by `guizo/ci/stack-programs.sh`, with both.

mod page;
#[cfg(panic = "unwind")]
mod whole;

use crate::{Counts, TooMany, hold, is_counting, run};
use std::hint::black_box;

#[cfg(panic = "unwind")]
#[global_allocator]
static COUNTING: crate::Counting = crate::Counting;

#[cfg(panic = "unwind")]
type Bytes = Vec<u8>;
#[cfg(not(panic = "unwind"))]
type Bytes = Vec<u8, crate::Counting>;

/// Memory for this many bytes, from the allocator that counts.
fn bytes(count: usize) -> Bytes {
    #[cfg(panic = "unwind")]
    let bytes = Vec::with_capacity(count);
    #[cfg(not(panic = "unwind"))]
    let bytes = Vec::with_capacity_in(count, crate::Counting);
    black_box(bytes)
}

fn count<T>(work: impl FnOnce() -> T) -> (T, Counts) {
    let (value, counts, _) = run(usize::MAX, work);
    (value, counts)
}

#[test]
fn a_program_that_does_not_name_the_allocator_is_known() {
    assert_eq!(is_counting(), cfg!(panic = "unwind"));
}

#[test]
fn code_that_allocates_nothing_has_no_numbers() {
    let (sum, counts) = count(|| (1..=100u32).map(black_box).sum::<u32>());
    assert_eq!((sum, counts), (5050, Counts::default()));
    assert_eq!(hold(0, || black_box(7)), Ok(7));
}

#[test]
fn what_is_held_and_what_is_freed_are_told_apart() {
    let (kept, counts) = count(|| {
        drop(bytes(1000));
        let first = bytes(100);
        let second = bytes(50);
        drop(first);
        second
    });
    assert_eq!(counts, Counts { allocations: 3, bytes: 1150, most_held: 1000, left: 50 });
    let ((), counts) = count(|| drop(kept));
    assert_eq!(counts, Counts { allocations: 0, bytes: 0, most_held: 0, left: -50 });
}

#[test]
fn a_vec_that_grows_counts_each_time() {
    let (list, counts) = count(|| {
        let mut list = bytes(32);
        list.extend(black_box([1; 32]));
        list.reserve_exact(32);
        list.extend(black_box([2; 32]));
        list
    });
    assert_eq!((list.len(), counts.allocations, counts.bytes), (64, 2, 32 + 64));
    assert_eq!((counts.left, counts.most_held), (64, 64));
}

#[test]
fn a_list_without_places_is_no_memory() {
    assert_eq!(count(|| drop(bytes(0))).1, Counts::default());
}

#[test]
fn more_than_agreed_is_told_with_the_first_too_many() {
    let three = || (bytes(16), bytes(17), bytes(18));
    assert!(hold(3, three).is_ok());
    let error = hold(2, || (three(), bytes(500))).unwrap_err();
    assert_eq!((error.agreed, error.first_over, error.counts.allocations), (2, Some(18), 4));
    assert_eq!(
        error.to_string(),
        "4 allocations, of 551 bytes in all, where 2 were agreed. The first too many asked for 18 bytes"
    );
    assert!(hold(usize::MAX, three).is_ok());
}

#[test]
fn a_part_can_be_counted_inside_of_the_whole() {
    let ((inner, last), outer) = count(|| {
        let before = bytes(100);
        let (three, inner) = count(|| (bytes(16), bytes(16), bytes(16)));
        drop((before, three));
        (inner, bytes(10))
    });
    assert_eq!((inner.allocations, inner.bytes, inner.most_held, inner.left), (3, 48, 48, 48));
    assert_eq!((outer.allocations, outer.bytes, outer.most_held, outer.left), (5, 158, 148, 10));
    drop(last);
    // What was agreed for the whole is broken inside of the part. That is known, but not by which one.
    let error = hold(1, || drop(hold(9, || (bytes(1), bytes(2))))).unwrap_err();
    assert_eq!((error.counts.allocations, error.first_over), (2, None));
    assert!(!error.to_string().contains("first"));
}

#[test]
fn each_thread_has_its_own_numbers() {
    let ((), counts) = count(|| {
        std::thread::scope(|scope| {
            let other = scope.spawn(|| count(|| drop(bytes(100_000))).1);
            assert_eq!(other.join().unwrap().bytes, 100_000);
        });
    });
    // Starting a thread allocates here, and what it did is not in it.
    assert!(counts.bytes < 100_000, "{counts:?}");
}

#[test]
fn an_error_without_the_first_too_many_is_whole() {
    let counts = Counts { allocations: 2, bytes: 9, most_held: 9, left: 0 };
    let error = TooMany { agreed: 1, first_over: None, counts };
    assert_eq!(error.to_string(), "2 allocations, of 9 bytes in all, where 1 were agreed");
}
