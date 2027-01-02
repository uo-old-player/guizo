// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Small graphs by chance, each asked in two ways: by the search, and by a slow look at every set of states.

use crate::{Model, Promises, Search, Trace, Why};

const MOST: usize = 6;

struct Graph {
    count: usize,
    /// From, to, and the sets of fair steps.
    arrows: Vec<(usize, usize, u8)>,
    good: u8,
    first: u8,
}

fn has(bits: u8, at: usize) -> bool {
    bits >> at & 1 == 1
}

impl Model for Graph {
    type State = usize;
    /// The number of an arrow.
    type Step = usize;
    fn starts(&self) -> Vec<usize> {
        vec![0]
    }
    fn steps(&self, _: &usize, steps: &mut Vec<usize>) {
        steps.extend(0..self.arrows.len());
    }
    fn after(&self, state: &usize, step: &usize) -> Option<usize> {
        let (from, to, _) = self.arrows[*step];
        (from == *state).then_some(to)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("always", |graph, state| has(graph.good, *state));
        all.sometimes("sometimes", |graph, state| has(graph.good, *state));
        all.stays_possible("possible", |graph, state| has(graph.good, *state));
        all.in_the_end("end", |graph, state| has(graph.good, *state));
        all.leads_to("leads", |graph, state| has(graph.first, *state), |graph, state| has(graph.good, *state));
        all.settles("settles", |graph, state| has(graph.good, *state));
        all.weakly_fair(|graph, step| graph.arrows[*step].2 & 1 != 0);
        all.strongly_fair(|graph, step| graph.arrows[*step].2 & 2 != 0);
    }
    fn may_end(&self, _: &usize) -> bool {
        true
    }
}

/// What the slow way says.
impl Graph {
    /// The states that `from` leads to through those of `inside`, `from` among them.
    fn reach(&self, from: u8, inside: u8) -> u8 {
        let mut seen = from & inside;
        for _ in 0..self.count {
            for &(a, b, _) in &self.arrows {
                if has(seen, a) && has(inside, b) {
                    seen |= 1 << b;
                }
            }
        }
        seen
    }

    fn ends(&self, state: usize) -> bool {
        !self.arrows.iter().any(|it| it.0 == state)
    }

    fn possible(&self, state: usize) -> u8 {
        self.arrows.iter().filter(|it| it.0 == state).fold(0, |sets, it| sets | it.2)
    }

    /// Whether a run that comes again and again to the states of `round`, and to no other, and took the sets `taken`,
    /// is fair.
    fn is_fair(&self, round: u8, taken: u8) -> bool {
        let states = || (0..self.count).filter(|&at| has(round, at));
        let weak = taken & 1 != 0 || states().any(|at| self.possible(at) & 1 == 0);
        let strong = taken & 2 != 0 || states().all(|at| self.possible(at) & 2 == 0);
        weak && strong
    }

    /// Whether some fair run starts in one of `from`, stays in `inside`, and is again and again in `wrong`.
    fn some_run(&self, from: u8, inside: u8, wrong: u8) -> bool {
        let seen = self.reach(from, inside);
        if (0..self.count).any(|at| has(seen & wrong, at) && self.ends(at)) {
            return true;
        }
        (1..1u8 << self.count).any(|round| {
            let own = |it: &&(usize, usize, u8)| has(round, it.0) && has(round, it.1);
            round & !seen == 0
                && round & wrong != 0
                && self.arrows.iter().any(|it| own(&it))
                && (0..self.count).filter(|&at| has(round, at)).all(|at| self.reach(1 << at, round) == round)
                && self.is_fair(round, self.arrows.iter().filter(own).fold(0, |sets, it| sets | it.2))
        })
    }

    /// The promises that are broken.
    fn broken(&self) -> Vec<&'static str> {
        let all = (1u8 << self.count) - 1;
        let seen = self.reach(1, all);
        let bad = all & !self.good;
        let stuck = (0..self.count).any(|at| has(seen, at) && self.reach(1 << at, all) & self.good == 0);
        [
            ("always", seen & bad != 0),
            ("sometimes", seen & self.good == 0),
            ("possible", stuck),
            ("end", self.some_run(1, bad, bad)),
            ("leads", self.some_run(seen & self.first, bad, bad)),
            ("settles", self.some_run(1, all, bad)),
        ]
        .into_iter()
        .filter(|it| it.1)
        .map(|it| it.0)
        .collect()
    }

    /// Whether `trace` is a run that breaks `promise` in the way that `why` says.
    fn shows(&self, promise: &str, why: Why, trace: &Trace<Graph>) -> bool {
        let mut at = trace.start;
        for &(step, to) in &trace.moves {
            assert_eq!((self.arrows[step].0, self.arrows[step].1), (at, to), "an arrow of the graph");
            at = to;
        }
        let all = (1u8 << self.count) - 1;
        let bad = |at: usize| !has(self.good, at);
        let states: Vec<usize> = std::iter::once(trace.start).chain(trace.moves.iter().map(|it| it.1)).collect();
        // What the promise asks of the states before the run ends or goes round.
        let before = match promise {
            "end" => states.iter().all(|&at| bad(at)),
            "leads" => {
                let last_good = states.iter().rposition(|&at| !bad(at)).map_or(0, |at| at + 1);
                states[last_good..].iter().any(|&at| has(self.first, at))
            }
            _ => true,
        };
        match why {
            Why::Broken => bad(at),
            Why::OutOfReach => self.reach(1 << at, all) & self.good == 0,
            Why::EndsWithout => before && bad(at) && self.ends(at),
            Why::GoesRound => {
                let first = trace.round.unwrap();
                let round = &trace.moves[first..];
                let ours = round.iter().fold(0, |bits, it| bits | 1 << it.1);
                let taken = round.iter().fold(0, |sets, it| sets | self.arrows[it.0].2);
                let is_bad = if promise == "settles" {
                    round.iter().any(|it| bad(it.1))
                } else {
                    round.iter().all(|it| bad(it.1))
                };
                before && !round.is_empty() && states[first] == at && is_bad && self.is_fair(ours, taken)
            }
            _ => false,
        }
    }
}

struct Chance(u64);

impl Chance {
    fn below(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % most
    }
}

#[test]
fn the_search_and_a_slow_look_at_every_set_agree() {
    let mut chance = Chance(0x9E37_79B9_7F4A_7C15);
    let mut seen = [0u32; 6];
    let mut round = 0;
    for _ in 0..4000 {
        let count = 1 + chance.below(MOST as u64) as usize;
        let mut arrows = Vec::new();
        for _ in 0..chance.below(count as u64 * 2 + 2) {
            let (from, to) = (chance.below(count as u64) as usize, chance.below(count as u64) as usize);
            // Most have no set, or a run would be fair by chance.
            let sets = if chance.below(2) == 0 { 0 } else { chance.below(4) as u8 };
            arrows.push((from, to, sets));
        }
        let all = (1u8 << count) - 1;
        let good = (chance.below(256) & chance.below(256)) as u8 & all;
        let graph = Graph { count, arrows, good, first: chance.below(256) as u8 & all };
        let report = Search { every: true, ..Search::default() }.check(&graph);
        let names: Vec<&str> = report.broken.iter().map(|it| it.promise).collect();
        assert_eq!(names, graph.broken(), "{:?}, good {good:b}, first {:b}\n{report}", graph.arrows, graph.first);
        assert_eq!(report.states as u32, graph.reach(1, all).count_ones());
        for broken in &report.broken {
            for (at, name) in ["always", "sometimes", "possible", "end", "leads", "settles"].iter().enumerate() {
                seen[at] += u32::from(*name == broken.promise);
            }
            round += u32::from(broken.why == Why::GoesRound);
            match &broken.trace {
                None => assert_eq!(broken.why, Why::Never),
                Some(trace) => {
                    assert!(graph.shows(broken.promise, broken.why, trace), "{:?}\n{broken}", graph.arrows);
                }
            }
        }
    }
    // Each promise was broken often, and kept often, or the test says little.
    assert!(seen.iter().all(|it| (200..3900).contains(it)), "{seen:?}");
    assert!(round > 500, "{round}");
}
