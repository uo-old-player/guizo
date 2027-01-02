// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The idea is after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// its `@budget(max_heap_allocs: ..)`. No code of it is here.

//! Counts what a piece of code allocates, so that it can be held to a number.
//!
//! The program that asks names [`Counting`] as its allocator, and then [`at_most`] ends it when a piece of code
//! allocates more than was agreed:
//!
//! ```ignore
//! #[global_allocator]
//! static COUNTING: allocations::Counting = allocations::Counting;
//!
//! fn main() {
//!     let sum = allocations::at_most(0, || (1..100u32).sum::<u32>());
//!     println!("{sum}");
//! }
//! ```
//!
//! [`count`] gives the numbers. Each thread has its own, so pieces that run side by side don't disturb each other. New
//! memory, and more memory for what is there, as when a `Vec` grows, count as one each. A program that forgot to name
//! the allocator is told so, since nothing would be counted.
//!
//! Where it stops: what other threads allocate for the code is not counted, nor is what C allocates by itself. The
//! program that runs the tests of a crate with Guizo has the default allocator, whatever the crate names, so there a
//! program of its own has to ask. With rustc a test can. A compiler can leave an allocation out, so the numbers of a
//! build with `-O` can be lower. Tested, not proved.

// An allocator is another trait for each compiler: `GlobalAlloc` for rustc, and `Allocator` for Guizo. What tells them
// apart is that a build with Guizo names no C library, as only one for Apple does with rustc.
#[cfg(all(target_env = "", not(target_vendor = "apple")))]
mod with_guizo;
#[cfg(not(all(target_env = "", not(target_vendor = "apple"))))]
mod with_rustc;

#[cfg(test)]
mod tests;

use std::cell::Cell;
use std::fmt::{self, Display, Formatter};
use std::hint::black_box;

/// The allocator that a program has if it names none, with a count for each thread.
#[derive(Clone, Copy, Default, Debug)]
pub struct Counting;

/// What a piece of code allocated.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Counts {
    /// How often it asked for memory.
    pub allocations: usize,
    /// How many bytes it asked for in all. Memory that grows counts with its new size.
    pub bytes: usize,
    /// The most bytes that it held at one time, over what the thread held before.
    pub most_held: usize,
    /// How many bytes it left allocated. It is less than zero if it freed what was there before.
    pub left: isize,
}

/// Code that allocated more than was agreed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TooMany {
    /// How many allocations were agreed.
    pub agreed: usize,
    /// How many bytes the first one after those asked for. It is not known if it came in a part of the code that was
    /// counted by itself.
    pub first_over: Option<usize>,
    /// All that was counted.
    pub counts: Counts,
}

impl Display for TooMany {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Counts { allocations, bytes, .. } = self.counts;
        write!(f, "{allocations} allocations, of {bytes} bytes in all, where {} were agreed", self.agreed)?;
        match self.first_over {
            Some(size) => write!(f, ". The first too many asked for {size} bytes"),
            None => Ok(()),
        }
    }
}

/// The numbers of a thread.
#[derive(Clone, Copy)]
struct Tally {
    allocations: usize,
    bytes: usize,
    held: isize,
    most_held: isize,
    /// The number of the first allocation that is too many, and what it asked for.
    limit: usize,
    first_over: Option<usize>,
}

thread_local! {
    static TALLY: Cell<Tally> = const {
        Cell::new(Tally { allocations: 0, bytes: 0, held: 0, most_held: 0, limit: usize::MAX, first_over: None })
    };
}

/// Changes the numbers of this thread. A thread that is about to end may have none any more. Nothing here allocates,
/// or it would call itself.
fn note(change: impl FnOnce(&mut Tally)) {
    let _ = TALLY.try_with(|cell| {
        let mut tally = cell.get();
        change(&mut tally);
        cell.set(tally);
    });
}

/// Memory of `size` bytes takes the place of `old` bytes. The library of Guizo asks for blocks of no bytes too, and
/// those are no memory.
fn note_new(size: usize, old: usize) {
    note(|tally| {
        tally.held = tally.held.wrapping_add(size as isize).wrapping_sub(old as isize);
        if size == 0 {
            return;
        }
        tally.allocations = tally.allocations.wrapping_add(1);
        tally.bytes = tally.bytes.wrapping_add(size);
        tally.most_held = tally.most_held.max(tally.held);
        if tally.allocations == tally.limit {
            tally.first_over = Some(size);
        }
    });
}

fn note_freed(size: usize) {
    note(|tally| tally.held = tally.held.wrapping_sub(size as isize));
}

/// Whether [`Counting`] is the allocator of this program.
pub fn is_counting() -> bool {
    let before = TALLY.get();
    drop(black_box(Box::new(black_box(1u8))));
    let counted = TALLY.get().allocations != before.allocations;
    // This one is nobody's.
    TALLY.set(before);
    counted
}

/// What `work` gave, what was counted, and the size of the allocation with the number `limit`.
fn run<T>(limit: usize, work: impl FnOnce() -> T) -> (T, Counts, Option<usize>) {
    let before = TALLY.get();
    let limit = before.allocations.wrapping_add(limit);
    TALLY.set(Tally { most_held: before.held, limit, first_over: None, ..before });
    let value = work();
    let after = TALLY.get();
    // Code that is counted can count a part of itself.
    let most_held = before.most_held.max(after.most_held);
    TALLY.set(Tally { most_held, limit: before.limit, first_over: before.first_over, ..after });
    let counts = Counts {
        allocations: after.allocations.wrapping_sub(before.allocations),
        bytes: after.bytes.wrapping_sub(before.bytes),
        most_held: after.most_held.wrapping_sub(before.held) as usize,
        left: after.held.wrapping_sub(before.held),
    };
    (value, counts, after.first_over)
}

/// Runs `work`, and gives what it gave with what this thread allocated in it.
///
/// # Panics
/// If [`Counting`] is not the allocator of the program.
pub fn count<T>(work: impl FnOnce() -> T) -> (T, Counts) {
    must_count();
    let (value, counts, _) = run(usize::MAX, work);
    (value, counts)
}

/// Runs `work`, and gives what it gave unless this thread allocated more than `agreed` times in it.
///
/// # Panics
/// If [`Counting`] is not the allocator of the program.
pub fn try_at_most<T>(agreed: usize, work: impl FnOnce() -> T) -> Result<T, TooMany> {
    must_count();
    hold(agreed, work)
}

fn hold<T>(agreed: usize, work: impl FnOnce() -> T) -> Result<T, TooMany> {
    let (value, counts, first_over) = run(agreed.saturating_add(1), work);
    if counts.allocations <= agreed { Ok(value) } else { Err(TooMany { agreed, first_over, counts }) }
}

fn must_count() {
    assert!(is_counting(), "nothing is counted: name `allocations::Counting` as the `#[global_allocator]`");
}

/// For a test: runs `work`, and ends the test if this thread allocated more than `agreed` times in it.
///
/// # Panics
/// If it did, or if [`Counting`] is not the allocator of the program.
#[track_caller]
pub fn at_most<T>(agreed: usize, work: impl FnOnce() -> T) -> T {
    match try_at_most(agreed, work) {
        Ok(value) => value,
        Err(too_many) => panic!("{too_many}"),
    }
}
