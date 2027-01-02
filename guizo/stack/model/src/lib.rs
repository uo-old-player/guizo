// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The idea is after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// its `pkg/verify`. No code of it is here.

//! Goes through every state that a design can reach, and shows the shortest way to one that breaks a promise.
//!
//! A [`Model`] says how the thing starts, which steps can come next, and what it promises. [`check`] takes every
//! step from every state, so an order of events that a test meets once in a million runs is met here for sure.
//! [The page of this library](https://github.com/guizo-project/guizo/blob/main/guizo/stack/model/README.md) has an
//! example.
//!
//! What can be promised is in [`Promises`]: what holds in every state, what stays possible, and what comes in the
//! end whatever happens, if the steps are fair. A state with no step after it is a dead end, and is reported unless
//! [`Model::may_end`] allows it. [`compare`] takes the real code through every step of the model. [`History`] asks
//! whether the answers that several threads got could have come one after the other.
//!
//! Where it stops: the states have to be finite in number and fit in memory, each kept once. A search that met a
//! limit never says that the promises hold: its [`Answer`] is [`Answer::Part`]. What is found is found in the
//! model, and the program can still differ from it. Tested, not proved: nothing here proves that the search leaves
//! no state out.

mod compare;
mod history;
mod report;
mod runs;
mod space;
#[cfg(test)]
mod tests;

pub use crate::compare::{Real, compare};
pub use crate::history::{Call, History, Object, Verdict};
pub use crate::report::{Answer, Broken, Limit, Report, Trace, Why};

use std::fmt::Debug;
use std::hash::Hash;

/// How a thing starts, what can happen to it, and what it promises.
///
/// The functions have to say the same each time they are asked the same.
pub trait Model: Sized {
    /// All that decides what can happen next. Two states that are equal are one.
    type State: Clone + Eq + Hash + Debug;
    /// Something that can happen.
    type Step: Debug;

    /// The states that it can start in.
    fn starts(&self) -> Vec<Self::State>;

    /// Adds what can happen in `state` to `steps`, which is empty.
    fn steps(&self, state: &Self::State, steps: &mut Vec<Self::Step>);

    /// The state after `step`, or `None` if it can't happen in `state`.
    ///
    /// Where states differ in nothing that matters, as when two workers changed places, this can give the same one
    /// for all of them. There are fewer then. Nothing checks that the difference does not matter.
    fn after(&self, state: &Self::State, step: &Self::Step) -> Option<Self::State>;

    /// Adds what it promises to `all`. [`Promises`] has the kinds.
    fn promises(&self, all: &mut Promises<Self>);

    /// Whether it is fine that nothing can happen after `state`. It is not, unless this says so.
    fn may_end(&self, _state: &Self::State) -> bool {
        false
    }
}

/// A question about a state.
pub type Asks<M> = fn(&M, &<M as Model>::State) -> bool;

/// What a model promises, and which of its steps can't be put off for ever.
pub struct Promises<M: Model> {
    pub(crate) list: Vec<Promise<M>>,
    pub(crate) fair: Vec<Fair<M>>,
}

pub(crate) struct Promise<M: Model> {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind<M>,
}

pub(crate) enum Kind<M: Model> {
    Always(Asks<M>),
    Sometimes(Asks<M>),
    StaysPossible(Asks<M>),
    LeadsTo(Option<Asks<M>>, Asks<M>),
    Settles(Asks<M>),
}

/// A set of steps of which one is taken, if one stays possible, or for `comes_back` if one is possible again and again.
pub(crate) struct Fair<M: Model> {
    pub(crate) among: fn(&M, &M::Step) -> bool,
    pub(crate) comes_back: bool,
}

impl<M: Model> Promises<M> {
    pub(crate) fn of(model: &M) -> Promises<M> {
        let mut all = Promises { list: Vec::new(), fair: Vec::new() };
        model.promises(&mut all);
        assert!(all.fair.len() <= 64, "a model has more than 64 sets of fair steps");
        all
    }

    fn add(&mut self, name: &'static str, kind: Kind<M>) {
        self.list.push(Promise { name, kind });
    }

    /// It holds in every state.
    pub fn always(&mut self, name: &'static str, holds: Asks<M>) {
        self.add(name, Kind::Always(holds));
    }

    /// It holds in some state. A model in which nothing happens keeps every promise of [`Promises::always`], and
    /// not this one.
    pub fn sometimes(&mut self, name: &'static str, holds: Asks<M>) {
        self.add(name, Kind::Sometimes(holds));
    }

    /// From every state there is a way to one where it holds. It says nothing of whether that way is taken.
    pub fn stays_possible(&mut self, name: &'static str, holds: Asks<M>) {
        self.add(name, Kind::StaysPossible(holds));
    }

    /// Whatever happens, there comes a state where it holds. It may stop holding after that.
    pub fn in_the_end(&mut self, name: &'static str, holds: Asks<M>) {
        self.add(name, Kind::LeadsTo(None, holds));
    }

    /// Whatever happens, a state where `first` holds is one where `then` holds, or one of those comes after it.
    pub fn leads_to(&mut self, name: &'static str, first: Asks<M>, then: Asks<M>) {
        self.add(name, Kind::LeadsTo(Some(first), then));
    }

    /// Whatever happens, from some state on it holds for good.
    pub fn settles(&mut self, name: &'static str, holds: Asks<M>) {
        self.add(name, Kind::Settles(holds));
    }

    /// If one of the steps that `among` names stays possible all the time, one of them is taken: a worker that can go
    /// on does go on. [`Promises::in_the_end`], [`Promises::leads_to`] and [`Promises::settles`] ask only for the runs
    /// in which that is so.
    pub fn weakly_fair(&mut self, among: fn(&M, &M::Step) -> bool) {
        self.fair.push(Fair { among, comes_back: false });
    }

    /// If one of the steps that `among` names is possible again and again, one of them is taken: a message that is sent
    /// again and again arrives once. It says more than [`Promises::weakly_fair`].
    pub fn strongly_fair(&mut self, among: fn(&M, &M::Step) -> bool) {
        self.fair.push(Fair { among, comes_back: true });
    }
}

/// How far a search goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Search {
    /// The most states that it keeps.
    pub states: usize,
    /// The most steps after a start.
    pub depth: usize,
    /// Whether it goes on after the first broken promise, to find the shortest way to break each of them.
    pub every: bool,
}

impl Default for Search {
    /// A million states, any depth, and the first broken promise ends it.
    fn default() -> Search {
        Search { states: 1_000_000, depth: usize::MAX, every: false }
    }
}

/// Goes through every state of `model`, up to a million.
///
/// # Panics
/// If the model has more than 64 sets of fair steps.
pub fn check<M: Model>(model: &M) -> Report<M> {
    Search::default().check(model)
}

impl Search {
    /// Goes through the states of `model`, as far as this search goes.
    ///
    /// # Panics
    /// If the model has more than 64 sets of fair steps.
    pub fn check<M: Model>(&self, model: &M) -> Report<M> {
        space::explore(model, self, false).1
    }
}
