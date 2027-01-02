// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What a search says.

use crate::Model;
use std::fmt::{self, Debug, Display, Formatter};

/// What a search saw, and what it found. It is shown with every step of what it found.
pub struct Report<M: Model> {
    /// How many states it saw.
    pub states: usize,
    /// How many steps it took, each from one state to another or to the same.
    pub steps: usize,
    /// How far the farthest state is from a start, in steps.
    pub depth: usize,
    /// The broken promises. Without [`crate::Search::every`] there is one at most.
    pub broken: Vec<Broken<M>>,
    /// The limit that ended the search before it saw every state.
    pub stopped: Option<Limit>,
}

/// What a search says in one word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    /// It saw every state, and every promise holds.
    Holds,
    /// A promise is broken.
    Broken,
    /// It met a limit. No state that it saw is wrong in itself, and it says nothing of the rest.
    Part,
}

/// A limit of a [`crate::Search`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limit {
    /// There are more states than it keeps.
    States,
    /// There are states more steps away than it goes.
    Depth,
}

/// A promise that does not hold.
pub struct Broken<M: Model> {
    /// The name of the promise, or what stands for it where every model promises it.
    pub promise: &'static str,
    /// In what way.
    pub why: Why,
    /// How it comes to that. There is none if the thing is that something never happens.
    pub trace: Option<Trace<M>>,
}

/// In what way a promise is broken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    /// The model gives no state to start in.
    NoStart,
    /// The last state breaks it. No way to such a state has fewer steps.
    Broken,
    /// Nothing can happen after the last state, and the model does not say that it may end there. No way to such a
    /// state has fewer steps.
    DeadEnd,
    /// No state keeps it.
    Never,
    /// No way leads from the last state to one that keeps it. No way to such a state has fewer steps.
    OutOfReach,
    /// The run ends in the last state, and what was promised did not come.
    EndsWithout,
    /// The run goes round for ever, and what was promised does not come.
    GoesRound,
    /// The real thing is not as the model says after the last step.
    Differs,
}

/// A run of a model: a start, and what happened.
pub struct Trace<M: Model> {
    /// The state it starts in.
    pub start: M::State,
    /// Each step with the state after it.
    pub moves: Vec<(M::Step, M::State)>,
    /// If it goes round: how many moves come before the part that is repeated for ever. That part is the rest.
    pub round: Option<usize>,
}

impl<M: Model> Trace<M> {
    /// The state it ends in.
    pub fn last(&self) -> &M::State {
        self.moves.last().map_or(&self.start, |(_, state)| state)
    }
}

impl<M: Model> Report<M> {
    /// What the search says in one word.
    pub fn answer(&self) -> Answer {
        if !self.broken.is_empty() {
            Answer::Broken
        } else if self.stopped.is_some() {
            Answer::Part
        } else {
            Answer::Holds
        }
    }

    /// For a test: ends it with what was found, unless every state was seen and every promise holds.
    ///
    /// # Panics
    /// If the answer is another than [`Answer::Holds`].
    pub fn assert_holds(&self) {
        assert!(self.answer() == Answer::Holds, "{self}");
    }
}

impl<M: Model> Display for Report<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let word = match self.answer() {
            Answer::Holds => "holds",
            Answer::Broken => "broken",
            Answer::Part => "part",
        };
        write!(f, "{word}: {} states, {} steps, {} deep", self.states, self.steps, self.depth)?;
        match self.stopped {
            Some(Limit::States) => write!(f, ". It stopped at the limit of states, and says nothing of the rest")?,
            Some(Limit::Depth) => write!(f, ". It stopped at the limit of depth, and says nothing of the rest")?,
            None => {}
        }
        for broken in &self.broken {
            write!(f, "\n{broken}")?;
        }
        Ok(())
    }
}

impl<M: Model> Display for Broken<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let why = match self.why {
            Why::NoStart => "there is no state to start in",
            Why::Broken => "the last state breaks it",
            Why::DeadEnd => "nothing can happen after the last state",
            Why::Never => "no state keeps it",
            Why::OutOfReach => "no way leads there from the last state",
            Why::EndsWithout => "the run ends without it",
            Why::GoesRound => "the run goes round without it",
            Why::Differs => "the real thing is not like the last state",
        };
        write!(f, "\"{}\": {why}", self.promise)?;
        if let Some(trace) = &self.trace {
            write!(f, "\n{trace}")?;
        }
        Ok(())
    }
}

impl<M: Model> Display for Trace<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "  start: {:?}", self.start)?;
        for (at, (step, state)) in self.moves.iter().enumerate() {
            if self.round == Some(at) {
                write!(f, "\n  and from here on, again and again:")?;
            }
            write!(f, "\n  {}. {step:?}: {state:?}", at + 1)?;
        }
        Ok(())
    }
}

impl<M: Model> Debug for Report<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl<M: Model> Debug for Broken<M> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}
