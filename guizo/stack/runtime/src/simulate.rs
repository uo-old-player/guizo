// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project on the executor of stack/runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

//! Runs tasks in a time and an order that a test chooses.
//!
//! `simulate` runs a future with a clock of its own, which jumps to the next deadline when every task waits, so a day
//! of `sleep` takes no time. The order of the tasks comes from a seed. `every_order` runs a future once for each order
//! that its tasks can take, and gives the first order that breaks the promise of the test, which `replay` runs again.
//!
//! A task gives way only where it waits, so these are all the orders that one thread can have. They are not those of
//! several threads. A simulation has no sockets and no other threads: a task that waits for a descriptor ends the
//! program with a message, and a run in which nothing can go on any more is `Stopped::Stuck`.

use std::future::Future;

use crate::executor::run_simulated;

/// Why a simulated run gave no output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stopped {
    /// Every task waits, and no clock will wake one.
    Stuck,
    /// The tasks took a million turns, and the future had not ended.
    Endless,
}

/// The numbers that a seed gives: SplitMix64, by Sebastiano Vigna, in the public domain.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Runs `future` to its end, with every task that it spawns, in simulated time. When several tasks can go on, `seed`
/// says which does. The same seed gives the same run.
pub fn simulate<F: Future>(seed: u64, future: F) -> Result<F::Output, Stopped> {
    let mut numbers = Seeded(seed);
    run_simulated(future, |ready| (numbers.next() % ready as u64) as usize)
}

/// Runs `future` in the order that `every_order` gave. Past the end of `order` the task that asked first goes on.
pub fn replay<F: Future>(order: &[usize], future: F) -> Result<F::Output, Stopped> {
    let mut step = 0;
    run_simulated(future, |ready| {
        let choice = if step < order.len() { order[step] } else { 0 };
        step += 1;
        if choice < ready { choice } else { ready - 1 }
    })
}

/// What `every_order` found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Orders {
    /// The promise held in every order there is. This is how many runs that took.
    Every(u64),
    /// It held in this many runs, and there are more orders than the limit let it try.
    Part(u64),
    /// It broke in this one.
    Broken(Broken),
}

/// An order that breaks the promise.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    /// What `replay` takes.
    pub order: Vec<usize>,
    /// Why the run gave no output, or nothing if it ended and the promise was false.
    pub stopped: Option<Stopped>,
    /// The runs up to this one.
    pub runs: u64,
}

/// Runs the future that `make` gives in each order that its tasks can take, `limit` runs at most, until one of them
/// gives `false`, gets stuck or does not end.
///
/// `make` has to start from the same state each time, and nothing but the order may change what the tasks do.
pub fn every_order<F: Future<Output = bool>>(limit: u64, mut make: impl FnMut() -> F) -> Orders {
    // The choices of a run, each with the number of tasks that could go on there.
    let mut path: Vec<(usize, usize)> = Vec::new();
    let mut runs = 0;
    while runs < limit {
        let mut step = 0;
        let ended = run_simulated(make(), |ready| {
            if step == path.len() {
                path.push((0, ready));
            }
            let (choice, before) = path[step];
            assert!(before == ready, "runtime: every_order: the tasks do something else in the same order");
            step += 1;
            choice
        });
        runs += 1;
        if ended != Ok(true) {
            let order = path.iter().map(|&(choice, _)| choice).collect();
            return Orders::Broken(Broken { order, stopped: ended.err(), runs });
        }
        // The next order: the last choice that has another one takes it, and what came after it starts again.
        while let Some((choice, ready)) = path.pop() {
            if choice + 1 < ready {
                path.push((choice + 1, ready));
                break;
            }
        }
        if path.is_empty() {
            return Orders::Every(runs);
        }
    }
    Orders::Part(runs)
}
