// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What comes after a state: whether a run can end, or go round for ever, without what was promised.
//!
//! A run that goes round for ever stays, from some step on, in states that all lead to each other. So the search
//! is for such a set of states, in which a run can go round and still be fair.

use crate::space::{Arrow, NONE, Space};
use crate::{Asks, Broken, Fair, Model, Why};

/// The first state from which no way leads to one where `holds` says yes.
pub(crate) fn out_of_reach<M: Model>(space: &Space<'_, M>, holds: Asks<M>) -> Option<u32> {
    let count = space.states.len();
    // The arrows the other way round: those that come to `n` are from `first[n]` to `first[n + 1]`.
    let mut first = vec![0usize; count + 1];
    for arrow in &space.arrows {
        first[arrow.to as usize + 1] += 1;
    }
    for at in 0..count {
        first[at + 1] += first[at];
    }
    let mut next = first.clone();
    let mut from = vec![0u32; space.arrows.len()];
    for state in 0..count as u32 {
        for arrow in space.leaving(state) {
            from[next[arrow.to as usize]] = state;
            next[arrow.to as usize] += 1;
        }
    }
    let mut reaches = vec![false; count];
    let mut open = Vec::new();
    for (at, state) in space.states.iter().enumerate() {
        if holds(space.model, state) {
            reaches[at] = true;
            open.push(at as u32);
        }
    }
    while let Some(state) = open.pop() {
        for &before in &from[first[state as usize]..first[state as usize + 1]] {
            if !reaches[before as usize] {
                reaches[before as usize] = true;
                open.push(before);
            }
        }
    }
    reaches.iter().position(|it| !it).map(|at| at as u32)
}

/// A run in which `first` held, or that just started, and `then` never comes.
pub(crate) fn leads_to<M: Model>(
    space: &Space<'_, M>,
    fair: &[Fair<M>],
    promise: &'static str,
    first: Option<Asks<M>>,
    then: Asks<M>,
) -> Option<Broken<M>> {
    let without: Vec<bool> = space.states.iter().map(|it| !then(space.model, it)).collect();
    let from = (0..space.states.len())
        .filter(|&at| {
            without[at]
                && match first {
                    Some(first) => first(space.model, &space.states[at]),
                    None => space.met[at].0 == NONE,
                }
        })
        .map(|at| at as u32)
        .collect();
    Around { space, fair, inside: without, wrong: None }.find(promise, from)
}

/// A run in which it is again and again so that `holds` says no.
pub(crate) fn settles<M: Model>(
    space: &Space<'_, M>,
    fair: &[Fair<M>],
    promise: &'static str,
    holds: Asks<M>,
) -> Option<Broken<M>> {
    let wrong = space.states.iter().map(|it| !holds(space.model, it)).collect();
    let from = (0..space.states.len()).filter(|&at| space.met[at].0 == NONE).map(|at| at as u32).collect();
    Around { space, fair, inside: vec![true; space.states.len()], wrong: Some(wrong) }.find(promise, from)
}

/// The search for a run that stays in some states and never leaves them.
struct Around<'a, 'm, M: Model> {
    space: &'a Space<'m, M>,
    fair: &'a [Fair<M>],
    /// The states that it may be in.
    inside: Vec<bool>,
    /// The states of which it has to come to one again and again, if not any will do.
    wrong: Option<Vec<bool>>,
}

/// One step of a run: from a state, by an arrow.
#[derive(Clone, Copy)]
struct Hop {
    from: u32,
    arrow: Arrow,
}

impl<M: Model> Around<'_, '_, M> {
    fn is_wrong(&self, state: u32) -> bool {
        self.wrong.as_ref().is_none_or(|it| it[state as usize])
    }

    /// The sets of fair steps of which one can be taken in `state`.
    fn possible(&self, state: u32) -> u64 {
        self.space.leaving(state).iter().fold(0, |sets, it| sets | it.sets)
    }

    fn find(&self, promise: &'static str, from: Vec<u32>) -> Option<Broken<M>> {
        let count = self.space.states.len();
        // Nearest first, from all of `from` at once.
        let mut met: Vec<Option<Hop>> = vec![None; count];
        let mut rank = vec![NONE; count];
        let mut order = Vec::new();
        for state in from {
            rank[state as usize] = order.len() as u32;
            order.push(state);
        }
        let mut at = 0;
        while at < order.len() {
            let state = order[at];
            at += 1;
            if self.space.leaving(state).is_empty() && self.is_wrong(state) {
                return Some(self.report(promise, Why::EndsWithout, &met, state, Vec::new()));
            }
            for &arrow in self.space.leaving(state) {
                if self.inside[arrow.to as usize] && rank[arrow.to as usize] == NONE {
                    rank[arrow.to as usize] = order.len() as u32;
                    met[arrow.to as usize] = Some(Hop { from: state, arrow });
                    order.push(arrow.to);
                }
            }
        }
        // The part of each state: states of two parts are not looked at together. Zero is outside of all.
        let mut part = vec![0u32; count];
        for &state in &order {
            part[state as usize] = 1;
        }
        let mut parts = 1;
        let mut open = vec![order];
        let mut best: Option<Vec<u32>> = None;
        while let Some(states) = open.pop() {
            for knot in self.knots(&states, &mut part, &mut parts) {
                let nearest = |it: &Vec<u32>| it.iter().map(|&state| rank[state as usize]).min();
                match self.judge(&knot, &part) {
                    Judged::Fair => {
                        if best.as_ref().is_none_or(|it| nearest(&knot) < nearest(it)) {
                            best = Some(knot);
                        }
                    }
                    Judged::Unfair => {}
                    Judged::Without(rest) => {
                        parts += 1;
                        for &state in &knot {
                            part[state as usize] = 0;
                        }
                        for &state in &rest {
                            part[state as usize] = parts;
                        }
                        open.push(rest);
                    }
                }
            }
        }
        let knot = best?;
        let start = *knot.iter().min_by_key(|&&state| rank[state as usize])?;
        // A knot that was judged fair is still one part: only the others are taken apart.
        Some(self.report(promise, Why::GoesRound, &met, start, self.round(&knot, &part, start)))
    }

    /// The sets of states of `states` that all lead to each other and in which a run can go on, each as a part of
    /// its own. This is the algorithm of Tarjan, with a list in place of the calls.
    fn knots(&self, states: &[u32], part: &mut [u32], parts: &mut u32) -> Vec<Vec<u32>> {
        let Some(&one) = states.first() else { return Vec::new() };
        let here = part[one as usize];
        let count = self.space.states.len();
        // One more than the order in which each was met, and the lowest that it leads back to.
        let mut number = vec![0u32; count];
        let mut low = vec![0u32; count];
        let mut next = 1;
        let mut stack = Vec::new();
        let mut calls: Vec<(u32, usize)> = Vec::new();
        let mut knots = Vec::new();
        for &root in states {
            if number[root as usize] != 0 {
                continue;
            }
            calls.push((root, 0));
            while let Some((state, taken)) = calls.pop() {
                let own = state as usize;
                if taken == 0 {
                    number[own] = next;
                    low[own] = next;
                    next += 1;
                    stack.push(state);
                }
                if let Some(arrow) = self.space.leaving(state).get(taken) {
                    calls.push((state, taken + 1));
                    let to = arrow.to as usize;
                    // A state whose knot is known has another part by now.
                    if part[to] == here {
                        if number[to] == 0 {
                            calls.push((arrow.to, 0));
                        } else {
                            low[own] = low[own].min(number[to]);
                        }
                    }
                    continue;
                }
                if let Some(&(before, _)) = calls.last() {
                    low[before as usize] = low[before as usize].min(low[own]);
                }
                if low[own] == number[own] {
                    *parts += 1;
                    let mut knot = Vec::new();
                    while let Some(member) = stack.pop() {
                        part[member as usize] = *parts;
                        knot.push(member);
                        if member == state {
                            break;
                        }
                    }
                    let goes_on = knot.len() > 1 || self.space.leaving(state).iter().any(|it| it.to == state);
                    if goes_on {
                        knots.push(knot);
                    }
                }
            }
        }
        knots
    }

    /// Whether a run can stay in `knot` for ever, come to a wrong state again and again, and be fair.
    fn judge(&self, knot: &[u32], part: &[u32]) -> Judged {
        if !knot.iter().any(|&state| self.is_wrong(state)) {
            return Judged::Unfair;
        }
        let here = part[knot[0] as usize];
        let mut taken = 0;
        let mut always = u64::MAX;
        for &state in knot {
            always &= self.possible(state);
            for arrow in self.space.leaving(state) {
                if part[arrow.to as usize] == here {
                    taken |= arrow.sets;
                }
            }
        }
        let mut must_go = 0;
        for (set, one) in self.fair.iter().enumerate() {
            if taken >> set & 1 == 1 {
                continue;
            }
            if one.comes_back {
                must_go |= 1 << set;
            } else if always >> set & 1 == 1 {
                // It is possible in every state here and leads out from each, so it is in a part of the knot too.
                return Judged::Unfair;
            }
        }
        // A run that never comes to a state where such a step is possible owes none.
        let rest: Vec<u32> = knot.iter().copied().filter(|&state| self.possible(state) & must_go == 0).collect();
        if rest.len() == knot.len() { Judged::Fair } else { Judged::Without(rest) }
    }

    /// A way from `start` through `knot` and back to it, which is fair and comes to a wrong state.
    fn round(&self, knot: &[u32], part: &[u32], start: u32) -> Vec<Hop> {
        let here = part[start as usize];
        let mut way: Vec<Hop> = Vec::new();
        let mut at = start;
        if self.wrong.is_some() && !self.is_wrong(at) {
            at = self.go(&mut way, here, part, at, &|state| self.is_wrong(state));
        }
        for (set, one) in self.fair.iter().enumerate() {
            let bit = 1u64 << set;
            let off = |state: u32| self.possible(state) & bit == 0;
            let taking = |state: u32| {
                self.space.leaving(state).iter().find(|it| it.sets & bit != 0 && part[it.to as usize] == here).copied()
            };
            if way.iter().any(|hop| hop.arrow.sets & bit != 0 || (!one.comes_back && off(hop.from))) {
                continue;
            }
            // A step of the set is taken, or the run comes to a state where none is possible. For a set that comes
            // back only the first will do, if one is possible here at all.
            if !one.comes_back && knot.iter().any(|&state| off(state)) {
                at = self.go(&mut way, here, part, at, &off);
            } else if knot.iter().any(|&state| taking(state).is_some()) {
                at = self.go(&mut way, here, part, at, &|state| taking(state).is_some());
                if let Some(arrow) = taking(at) {
                    way.push(Hop { from: at, arrow });
                    at = arrow.to;
                }
            }
        }
        if way.is_empty()
            && let Some(&arrow) = self.space.leaving(at).iter().find(|it| part[it.to as usize] == here)
        {
            way.push(Hop { from: at, arrow });
            at = arrow.to;
        }
        self.go(&mut way, here, part, at, &|state| state == start);
        way
    }

    /// Adds the shortest way from `from` to a state that `is_it`, inside of the part `here`, and says which it is.
    fn go(&self, way: &mut Vec<Hop>, here: u32, part: &[u32], from: u32, is_it: &dyn Fn(u32) -> bool) -> u32 {
        let mut met: Vec<Option<Hop>> = vec![None; self.space.states.len()];
        let mut order = vec![from];
        let mut at = 0;
        while at < order.len() {
            let state = order[at];
            at += 1;
            if is_it(state) {
                let mut back = Vec::new();
                let mut place = state;
                while place != from {
                    let Some(hop) = met[place as usize] else { break };
                    back.push(hop);
                    place = hop.from;
                }
                back.reverse();
                way.extend(back);
                return state;
            }
            for &arrow in self.space.leaving(state) {
                if part[arrow.to as usize] == here && arrow.to != from && met[arrow.to as usize].is_none() {
                    met[arrow.to as usize] = Some(Hop { from: state, arrow });
                    order.push(arrow.to);
                }
            }
        }
        from
    }

    /// The run that comes to `state` as `met` says, and goes on with `round`.
    fn report(&self, promise: &'static str, why: Why, met: &[Option<Hop>], state: u32, round: Vec<Hop>) -> Broken<M> {
        let mut inside = Vec::new();
        let mut at = state;
        while let Some(hop) = met[at as usize] {
            inside.push((hop.arrow.step, at));
            at = hop.from;
        }
        let (start, mut way) = self.space.way_to(at);
        way.extend(inside.into_iter().rev());
        let before = way.len();
        way.extend(round.iter().map(|hop| (hop.arrow.step, hop.arrow.to)));
        let round = (why == Why::GoesRound).then_some(before);
        Broken { promise, why, trace: Some(self.space.trace(start, &way, round)) }
    }
}

enum Judged {
    /// A fair run can stay in all of it.
    Fair,
    /// No fair run stays in it, or in a part of it.
    Unfair,
    /// A fair run can only stay in these of its states.
    Without(Vec<u32>),
}
