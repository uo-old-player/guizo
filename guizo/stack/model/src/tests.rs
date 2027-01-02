// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

mod compare;
mod delivery;
mod graphs;
mod history;
mod page;
mod peterson;

use crate::{Answer, Limit, Model, Promises, Search, Why, check};

/// Counts up to `most`, by one or by three.
struct Counter {
    most: u32,
    never: u32,
}

impl Model for Counter {
    type State = u32;
    type Step = u32;
    fn starts(&self) -> Vec<u32> {
        vec![0]
    }
    fn steps(&self, _: &u32, steps: &mut Vec<u32>) {
        steps.extend([1, 3]);
    }
    fn after(&self, state: &u32, step: &u32) -> Option<u32> {
        (state + step <= self.most).then_some(state + step)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("it is another number", |model, state| *state != model.never);
    }
    fn may_end(&self, state: &u32) -> bool {
        *state == self.most
    }
}

#[test]
fn every_state_and_every_step_is_counted() {
    let report = check(&Counter { most: 10, never: 99 });
    assert_eq!(report.answer(), Answer::Holds);
    assert_eq!((report.states, report.steps, report.depth), (11, 10 + 8, 4));
    report.assert_holds();
    assert_eq!(report.to_string(), "holds: 11 states, 18 steps, 4 deep");
}

#[test]
fn the_way_to_a_broken_promise_is_the_shortest() {
    let report = check(&Counter { most: 100, never: 31 });
    assert_eq!(report.answer(), Answer::Broken);
    assert_eq!(report.broken.len(), 1);
    assert_eq!(report.broken[0].why, Why::Broken);
    let trace = report.broken[0].trace.as_ref().unwrap();
    assert_eq!((trace.start, *trace.last(), trace.round), (0, 31, None));
    // Ten times three and once one: no way has fewer.
    assert_eq!(trace.moves.len(), 11);
    assert_eq!(report.depth, 11);
    let mut at = trace.start;
    for (step, after) in &trace.moves {
        at += step;
        assert_eq!(at, *after);
    }
}

#[test]
fn a_start_that_breaks_a_promise_needs_no_step() {
    let report = check(&Counter { most: 5, never: 0 });
    assert_eq!(report.broken[0].trace.as_ref().unwrap().moves.len(), 0);
    assert_eq!((report.states, report.steps), (1, 0));
}

#[test]
fn a_search_that_met_a_limit_never_says_that_it_holds() {
    let model = Counter { most: 1000, never: 5000 };
    let report = Search { states: 100, ..Search::default() }.check(&model);
    assert_eq!((report.answer(), report.stopped, report.states), (Answer::Part, Some(Limit::States), 100));
    // In seven steps it comes to 21, and to all below but 20.
    let report = Search { depth: 7, ..Search::default() }.check(&model);
    assert_eq!((report.answer(), report.stopped, report.states), (Answer::Part, Some(Limit::Depth), 21));
    assert!(report.to_string().starts_with("part: 21 states"));
    let report = Search { states: 0, ..Search::default() }.check(&model);
    assert_eq!((report.answer(), report.states), (Answer::Part, 0));
}

#[test]
fn a_limit_that_is_just_enough_is_no_limit() {
    let model = Counter { most: 1000, never: 5000 };
    let exact = Search { states: 1001, ..Search::default() }.check(&model);
    assert_eq!(exact.answer(), Answer::Holds);
    let deep = exact.depth;
    assert_eq!(Search { depth: deep, ..Search::default() }.check(&model).answer(), Answer::Holds);
    assert_eq!(Search { depth: deep - 1, ..Search::default() }.check(&model).answer(), Answer::Part);
    assert_eq!(Search { states: 1000, ..Search::default() }.check(&model).answer(), Answer::Part);
}

#[test]
fn a_broken_promise_counts_more_than_a_limit() {
    let report = Search { states: 50, every: true, ..Search::default() }.check(&Counter { most: 1000, never: 9 });
    assert_eq!((report.answer(), report.stopped), (Answer::Broken, Some(Limit::States)));
}

/// Walks to the right, and can fall into a hole that `hole` names.
struct Corridor {
    hole: Option<u8>,
    starts: Vec<u8>,
}

impl Model for Corridor {
    type State = u8;
    type Step = &'static str;
    fn starts(&self) -> Vec<u8> {
        self.starts.clone()
    }
    fn steps(&self, state: &u8, steps: &mut Vec<&'static str>) {
        if Some(*state) != self.hole && *state < 6 {
            steps.extend(["right", "stay"]);
        }
        if *state == 6 {
            steps.push("home");
        }
    }
    fn after(&self, state: &u8, step: &&'static str) -> Option<u8> {
        Some(match *step {
            "right" => state + 1,
            "home" => 0,
            _ => *state,
        })
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.sometimes("it comes to the end", |_, state| *state == 6);
        all.stays_possible("it can come home", |_, state| *state == 0);
        all.always("it stays inside", |_, state| *state < 7);
    }
}

#[test]
fn a_state_with_nothing_after_it_is_found() {
    let report = check(&Corridor { hole: Some(4), starts: vec![0] });
    assert_eq!(report.broken[0].why, Why::DeadEnd);
    let trace = report.broken[0].trace.as_ref().unwrap();
    assert_eq!((trace.moves.len(), *trace.last()), (4, 4));
    assert!(check(&Corridor { hole: None, starts: vec![0] }).answer() == Answer::Holds);
}

#[test]
fn every_broken_promise_comes_with_its_own_way() {
    let search = Search { every: true, ..Search::default() };
    let report = search.check(&Corridor { hole: Some(2), starts: vec![0] });
    let found: Vec<_> = report.broken.iter().map(|it| (it.promise, it.why)).collect();
    assert_eq!(
        found,
        [
            ("nothing is stuck", Why::DeadEnd),
            ("it comes to the end", Why::Never),
            ("it can come home", Why::OutOfReach),
        ]
    );
    // Home is out of reach as soon as it left, and the hole is one step farther.
    assert_eq!(report.broken[2].trace.as_ref().unwrap().moves.len(), 1);
    assert!(report.broken[1].trace.is_none());
    let text = report.to_string();
    assert!(
        text.contains("\"it can come home\": no way leads there from the last state\n  start: 0\n  1. \"right\": 1"),
        "{text}"
    );
}

#[test]
fn a_model_that_can_not_start_does_not_hold() {
    let report = check(&Corridor { hole: None, starts: Vec::new() });
    assert_eq!((report.answer(), report.broken[0].why), (Answer::Broken, Why::NoStart));
}

#[test]
fn starts_that_are_equal_are_one() {
    let report = check(&Corridor { hole: None, starts: vec![3, 3, 5, 3] });
    assert_eq!((report.states, report.depth), (7, 4));
}

/// The cells of a cube of ten thousand and more, to have the table of the states grow many times.
struct Cube;

impl Model for Cube {
    type State = [u16; 3];
    type Step = usize;
    fn starts(&self) -> Vec<[u16; 3]> {
        vec![[0; 3]]
    }
    fn steps(&self, _: &[u16; 3], steps: &mut Vec<usize>) {
        steps.extend(0..3);
    }
    fn after(&self, state: &[u16; 3], step: &usize) -> Option<[u16; 3]> {
        let mut next = *state;
        next[*step] += 1;
        (next[*step] < 30).then_some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.in_the_end("it fills up", |_, state| *state == [29; 3]);
    }
    fn may_end(&self, _: &[u16; 3]) -> bool {
        true
    }
}

#[test]
fn many_states_are_each_kept_once() {
    let report = check(&Cube);
    assert_eq!(report.answer(), Answer::Holds);
    assert_eq!((report.states, report.steps, report.depth), (27_000, 3 * 29 * 900, 87));
}
