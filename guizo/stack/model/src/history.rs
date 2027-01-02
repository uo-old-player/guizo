// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Whether calls that ran at the same time look as if each took effect at one moment.
//!
//! The search is that of Wing and Gong, "Testing and Verifying Concurrent Objects" (1993), with the memory of what
//! was tried that Lowe added in "Testing for Linearizability" (2017).

use std::collections::HashSet;
use std::fmt::{self, Debug, Display, Formatter};
use std::hash::{Hash, RandomState};

/// What a thing that many threads use does, if they call it one at a time.
pub trait Object {
    /// What it holds.
    type State: Clone + Eq + Hash;
    /// What it can be asked.
    type Ask: Debug;
    /// What it says.
    type Answer: PartialEq + Debug;

    /// What it holds at first.
    fn start(&self) -> Self::State;

    /// What it holds after `ask`, and what it says.
    fn call(&self, state: &Self::State, ask: &Self::Ask) -> (Self::State, Self::Answer);
}

/// The calls of a run, in the order in which they began and ended.
///
/// Threads share one behind a lock. Each calls [`History::begin`] before its call and [`History::end`] after it. A
/// call that does not end may have taken effect at any time after it began, or not at all.
pub struct History<O: Object> {
    calls: Vec<Record<O>>,
    clock: usize,
}

struct Record<O: Object> {
    ask: O::Ask,
    answer: Option<O::Answer>,
    began: usize,
    /// `usize::MAX` if it did not end.
    ended: usize,
}

/// A call that began.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Call(usize);

/// Whether there is an order of the calls that explains the answers. A call is named by its number, from zero, in the
/// order in which they began.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Verdict {
    /// This order does. A call that did not end can be missing.
    Order(Vec<usize>),
    /// None does. This is the longest beginning of an order that explains the answers of its calls.
    NoOrder(Vec<usize>),
    /// The search met its limit, and says nothing.
    Part,
}

impl<O: Object> Default for History<O> {
    fn default() -> History<O> {
        History::new()
    }
}

impl<O: Object> History<O> {
    /// A run without calls.
    pub fn new() -> History<O> {
        History { calls: Vec::new(), clock: 0 }
    }

    /// A call begins.
    pub fn begin(&mut self, ask: O::Ask) -> Call {
        self.clock += 1;
        self.calls.push(Record { ask, answer: None, began: self.clock, ended: usize::MAX });
        Call(self.calls.len() - 1)
    }

    /// A call ended with an answer. A second end of the same call changes nothing.
    ///
    /// # Panics
    /// If `call` is one of another history, and this one has fewer calls.
    pub fn end(&mut self, call: Call, answer: O::Answer) {
        let record = &mut self.calls[call.0];
        if record.answer.is_none() {
            self.clock += 1;
            record.ended = self.clock;
            record.answer = Some(answer);
        }
    }

    /// Looks for an order of the calls in which `object`, asked one at a time, gives the same answers. A call that
    /// ended before another began stands before it. It tries `most` beginnings of an order at most.
    pub fn explain(&self, object: &O, most: usize) -> Verdict {
        let mut order: Vec<usize> = Vec::new();
        let mut longest = Vec::new();
        let mut done = vec![0u64; self.calls.len().div_ceil(64)];
        // What the object holds after the calls of `order` up to each, and the next call to try there.
        let mut open = vec![(object.start(), 0)];
        let mut tried: HashSet<(Vec<u64>, O::State), RandomState> = HashSet::with_hasher(RandomState::new());
        while let Some((state, next)) = open.last_mut() {
            let left = |at: usize| done[at / 64] >> (at % 64) & 1 == 0;
            // A call can come next if it began before the first end of those that are left.
            let ends = self.calls.iter().enumerate().filter(|(at, _)| left(*at)).map(|(_, record)| record.ended);
            let first_end = ends.min().unwrap_or(usize::MAX);
            if first_end == usize::MAX {
                return Verdict::Order(order);
            }
            let mut found = None;
            while *next < self.calls.len() && found.is_none() {
                let at = *next;
                *next += 1;
                let record = &self.calls[at];
                if !left(at) || record.began > first_end {
                    continue;
                }
                let (after, answer) = object.call(state, &record.ask);
                if record.answer.as_ref().is_some_and(|it| *it != answer) {
                    continue;
                }
                let mut with = done.clone();
                with[at / 64] |= 1 << (at % 64);
                if tried.contains(&(with.clone(), after.clone())) {
                    continue;
                }
                if tried.len() >= most {
                    return Verdict::Part;
                }
                tried.insert((with.clone(), after.clone()));
                found = Some((at, with, after));
            }
            if let Some((at, with, after)) = found {
                done = with;
                order.push(at);
                if order.len() > longest.len() {
                    longest = order.clone();
                }
                open.push((after, 0));
            } else {
                open.pop();
                if let Some(at) = order.pop() {
                    done[at / 64] &= !(1 << (at % 64));
                }
            }
        }
        Verdict::NoOrder(longest)
    }

    /// For a test: ends it with the calls, unless there is an order that explains them.
    ///
    /// # Panics
    /// If there is no such order, or none was found among a million beginnings.
    pub fn assert_explained(&self, object: &O) {
        let verdict = self.explain(object, 1_000_000);
        assert!(matches!(verdict, Verdict::Order(_)), "no order of these calls is known: {verdict:?}\n{self}");
    }
}

impl<O: Object> Display for History<O> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for (at, record) in self.calls.iter().enumerate() {
            match &record.answer {
                Some(answer) => {
                    let (began, ended) = (record.began, record.ended);
                    writeln!(f, "  {at}. {:?}: {answer:?}, from {began} to {ended}", record.ask)?;
                }
                None => writeln!(f, "  {at}. {:?}: it began at {}, and did not end", record.ask, record.began)?,
            }
        }
        Ok(())
    }
}
