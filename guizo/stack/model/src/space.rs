// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The search: every state once, nearest first.

use crate::{Broken, Fair, Kind, Limit, Model, Promise, Promises, Report, Search, Trace, Why, runs};
use std::hash::{DefaultHasher, Hash, Hasher};

/// Stands where there is no state.
pub(crate) const NONE: u32 = u32::MAX;

/// One step, from a state that the place of this in [`Space::arrows`] gives.
#[derive(Clone, Copy)]
pub(crate) struct Arrow {
    pub(crate) to: u32,
    /// Which of the steps that the model gives for the state.
    pub(crate) step: u32,
    /// The sets of fair steps that it is in, a bit for each.
    pub(crate) sets: u64,
}

/// The states that a search saw, in the order in which it met them, which is that of their distance from a start.
pub(crate) struct Space<'a, M: Model> {
    pub(crate) model: &'a M,
    pub(crate) states: Vec<M::State>,
    /// How each was met: from which state, and by which of its steps.
    pub(crate) met: Vec<(u32, u32)>,
    /// The arrows that leave the state `n` are those from `first[n]` to `first[n + 1]`.
    pub(crate) first: Vec<usize>,
    pub(crate) arrows: Vec<Arrow>,
    index: Index,
    /// Whether the arrows are kept.
    keep: bool,
}

/// Where each state is in the list, by its hash. A state is compared whole, so two of one hash stay two.
struct Index {
    /// A hash, and one more than the place of the state. Zero is an empty slot. The length is a power of two.
    slots: Vec<(u32, u32)>,
    used: usize,
}

fn hash_of<S: Hash>(state: &S) -> u32 {
    let mut hasher = DefaultHasher::new();
    state.hash(&mut hasher);
    hasher.finish() as u32
}

impl Index {
    /// The place of `state`, or the slot where it goes.
    fn find<S: Eq>(&self, states: &[S], state: &S, hash: u32) -> Result<u32, usize> {
        let mask = self.slots.len() - 1;
        let mut slot = hash as usize & mask;
        loop {
            let (other, place) = self.slots[slot];
            if place == 0 {
                return Err(slot);
            }
            if other == hash && states[place as usize - 1] == *state {
                return Ok(place - 1);
            }
            slot = (slot + 1) & mask;
        }
    }

    fn put(&mut self, slot: usize, hash: u32, place: usize) {
        self.slots[slot] = (hash, place as u32 + 1);
        self.used += 1;
        if self.used * 2 < self.slots.len() {
            return;
        }
        let old = std::mem::replace(&mut self.slots, vec![(0, 0); self.used * 4]);
        let mask = self.slots.len() - 1;
        for (hash, place) in old {
            if place != 0 {
                let mut slot = hash as usize & mask;
                while self.slots[slot].1 != 0 {
                    slot = (slot + 1) & mask;
                }
                self.slots[slot] = (hash, place);
            }
        }
    }
}

impl<'a, M: Model> Space<'a, M> {
    /// Adds `state` unless it is there. Says where it is, and whether it is new, or `None` if `most` are there.
    fn add(&mut self, state: M::State, from: (u32, u32), most: usize) -> Option<(u32, bool)> {
        let hash = hash_of(&state);
        match self.index.find(&self.states, &state, hash) {
            Ok(place) => Some((place, false)),
            Err(_) if self.states.len() >= most => None,
            Err(slot) => {
                self.states.push(state);
                self.met.push(from);
                self.index.put(slot, hash, self.states.len() - 1);
                Some((self.states.len() as u32 - 1, true))
            }
        }
    }

    /// The arrows that leave `state`.
    pub(crate) fn leaving(&self, state: u32) -> &[Arrow] {
        &self.arrows[self.first[state as usize]..self.first[state as usize + 1]]
    }

    /// The shortest way to `state` from a start: that start, and a step and a state each time.
    pub(crate) fn way_to(&self, state: u32) -> (u32, Vec<(u32, u32)>) {
        let mut at = state;
        let mut way = Vec::new();
        while self.met[at as usize].0 != NONE {
            let (from, step) = self.met[at as usize];
            way.push((step, at));
            at = from;
        }
        way.reverse();
        (at, way)
    }

    /// The step number `step` of `state`.
    pub(crate) fn step(&self, state: u32, step: u32) -> M::Step {
        let mut steps = Vec::new();
        self.model.steps(&self.states[state as usize], &mut steps);
        steps.swap_remove(step as usize)
    }

    /// The run that starts in `start` and takes `way`.
    pub(crate) fn trace(&self, start: u32, way: &[(u32, u32)], round: Option<usize>) -> Trace<M> {
        let mut at = start;
        let mut moves = Vec::with_capacity(way.len());
        for &(step, to) in way {
            moves.push((self.step(at, step), self.states[to as usize].clone()));
            at = to;
        }
        Trace { start: self.states[start as usize].clone(), moves, round }
    }

    /// The report of a broken promise at the end of the shortest way to `state`.
    pub(crate) fn broken_at(&self, promise: &'static str, why: Why, state: u32) -> Broken<M> {
        let (start, way) = self.way_to(state);
        Broken { promise, why, trace: Some(self.trace(start, &way, None)) }
    }
}

/// The promises of a model while a search goes on.
struct Watch<M: Model> {
    promises: Vec<Promise<M>>,
    /// Those that need no more looks: a broken [`Promises::always`], and a [`Promises::sometimes`] that was seen.
    settled: Vec<bool>,
}

impl<M: Model> Watch<M> {
    /// Asks the promises about a state that was just met.
    fn look(&mut self, space: &Space<'_, M>, state: u32, broken: &mut Vec<Broken<M>>) {
        for (promise, settled) in self.promises.iter().zip(&mut self.settled) {
            if *settled {
                continue;
            }
            match promise.kind {
                Kind::Always(holds) if !holds(space.model, &space.states[state as usize]) => {
                    *settled = true;
                    broken.push(space.broken_at(promise.name, Why::Broken, state));
                }
                Kind::Sometimes(holds) if holds(space.model, &space.states[state as usize]) => *settled = true,
                _ => {}
            }
        }
    }
}

/// Takes every step from every state, nearest first.
///
/// The arrows are kept if `keep` says so, or a promise is about what comes after a state.
pub(crate) fn explore<'a, M: Model>(model: &'a M, search: &Search, keep: bool) -> (Space<'a, M>, Report<M>) {
    let Promises { list: promises, fair } = Promises::of(model);
    let keep = keep || promises.iter().any(|it| !matches!(it.kind, Kind::Always(_) | Kind::Sometimes(_)));
    let settled = vec![false; promises.len()];
    let mut watch = Watch { promises, settled };
    let mut space = Space {
        model,
        states: Vec::new(),
        met: Vec::new(),
        first: vec![0],
        arrows: Vec::new(),
        index: Index { slots: vec![(0, 0); 64], used: 0 },
        keep,
    };
    let mut report = Report { states: 0, steps: 0, depth: 0, broken: Vec::new(), stopped: None };
    // The states have 32 bits of room, and the last number stands for none.
    let most = search.states.min(NONE as usize - 1);
    walk(&mut space, &mut watch, &fair, search, most, &mut report);
    report.states = space.states.len();
    if space.states.is_empty() && report.stopped.is_none() {
        report.broken.push(Broken { promise: "it can start", why: Why::NoStart, trace: None });
    } else if report.stopped.is_none() && (search.every || report.broken.is_empty()) {
        for (promise, settled) in watch.promises.iter().zip(&watch.settled) {
            let found = match promise.kind {
                Kind::Always(_) => None,
                Kind::Sometimes(_) if *settled => None,
                Kind::Sometimes(_) => Some(Broken { promise: promise.name, why: Why::Never, trace: None }),
                Kind::StaysPossible(holds) => {
                    runs::out_of_reach(&space, holds).map(|state| space.broken_at(promise.name, Why::OutOfReach, state))
                }
                Kind::LeadsTo(first, then) => runs::leads_to(&space, &fair, promise.name, first, then),
                Kind::Settles(holds) => runs::settles(&space, &fair, promise.name, holds),
            };
            report.broken.extend(found);
            if !search.every && !report.broken.is_empty() {
                break;
            }
        }
    }
    (space, report)
}

fn walk<M: Model>(
    space: &mut Space<'_, M>,
    watch: &mut Watch<M>,
    fair: &[Fair<M>],
    search: &Search,
    most: usize,
    report: &mut Report<M>,
) {
    let model = space.model;
    for start in model.starts() {
        match space.add(start, (NONE, 0), most) {
            None => {
                report.stopped = Some(Limit::States);
                return;
            }
            Some((place, true)) => {
                watch.look(space, place, &mut report.broken);
                if !search.every && !report.broken.is_empty() {
                    return;
                }
            }
            Some((_, false)) => {}
        }
    }
    let mut steps = Vec::new();
    let mut at = 0;
    // The first state that is farther than `report.depth`.
    let mut farther = space.states.len();
    let mut dead_end = false;
    while at < space.states.len() {
        if at == farther {
            report.depth += 1;
            farther = space.states.len();
        }
        steps.clear();
        model.steps(&space.states[at], &mut steps);
        let mut moved = false;
        for (number, step) in steps.iter().enumerate() {
            let Some(next) = model.after(&space.states[at], step) else { continue };
            moved = true;
            report.steps += 1;
            let far = report.depth >= search.depth;
            let known = space.states.len();
            let Some((to, new)) = space.add(next, (at as u32, number as u32), if far { known } else { most }) else {
                if far {
                    report.stopped = Some(Limit::Depth);
                    continue;
                }
                report.stopped = Some(Limit::States);
                return;
            };
            if space.keep {
                let mut sets = 0;
                for (set, one) in fair.iter().enumerate() {
                    if (one.among)(model, step) {
                        sets |= 1 << set;
                    }
                }
                space.arrows.push(Arrow { to, step: number as u32, sets });
            }
            if new {
                watch.look(space, to, &mut report.broken);
                if !search.every && !report.broken.is_empty() {
                    report.depth += 1;
                    return;
                }
            }
        }
        if space.keep {
            space.first.push(space.arrows.len());
        }
        if !moved && !dead_end && !model.may_end(&space.states[at]) {
            dead_end = true;
            report.broken.push(space.broken_at("nothing is stuck", Why::DeadEnd, at as u32));
            if !search.every {
                return;
            }
        }
        at += 1;
    }
}
