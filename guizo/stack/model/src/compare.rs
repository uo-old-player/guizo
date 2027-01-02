// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The real thing beside its model.

use crate::{Broken, Model, Report, Search, Why, space};

/// Real code that does what a model says.
pub trait Real<M: Model> {
    /// Does `step`, which the model allows now.
    fn step(&mut self, step: &M::Step);

    /// Whether it is now as the model says.
    fn is_like(&self, state: &M::State) -> bool;
}

const DIFFERS: &str = "the real thing does what the model says";

/// Goes through every state of `model`, and has a new real thing take every step from each.
///
/// `begin` makes the real thing for a state that the model starts in. The report has the first step after which the
/// real thing is not as the model says. If a promise of the model is broken, that is reported, and nothing is
/// compared. Each step is taken after the shortest way to its state, so the work is the number of steps times the
/// depth.
///
/// # Panics
/// If the model has more than 64 sets of fair steps, or the real thing panics.
pub fn compare<M: Model, R: Real<M>>(model: &M, search: &Search, begin: impl Fn(&M::State) -> R) -> Report<M> {
    let (space, mut report) = space::explore(model, search, true);
    if !report.broken.is_empty() {
        return report;
    }
    // A search that stopped may have no arrows for its last states.
    for state in 0..space.first.len() as u32 - 1 {
        let (start, way) = space.way_to(state);
        let before = space.trace(start, &way, None);
        if way.is_empty() && !begin(&before.start).is_like(&before.start) {
            report.broken.push(Broken { promise: DIFFERS, why: Why::Differs, trace: Some(before) });
            return report;
        }
        for arrow in space.leaving(state) {
            let mut real = begin(&before.start);
            for (step, _) in &before.moves {
                real.step(step);
            }
            let step = space.step(state, arrow.step);
            real.step(&step);
            let after = &space.states[arrow.to as usize];
            if !real.is_like(after) {
                let mut trace = before;
                trace.moves.push((step, after.clone()));
                report.broken.push(Broken { promise: DIFFERS, why: Why::Differs, trace: Some(trace) });
                return report;
            }
        }
    }
    report
}
