// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A ring of three places beside the queue that it should be.

use crate::{Answer, Model, Promises, Real, Search, Why, compare};

struct Queue;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Put(u8),
    Take,
}

impl Model for Queue {
    type State = Vec<u8>;
    type Step = Step;
    fn starts(&self) -> Vec<Vec<u8>> {
        vec![Vec::new()]
    }
    fn steps(&self, state: &Vec<u8>, steps: &mut Vec<Step>) {
        if state.len() < 3 {
            steps.extend([Step::Put(1), Step::Put(2)]);
        }
        if !state.is_empty() {
            steps.push(Step::Take);
        }
    }
    fn after(&self, state: &Vec<u8>, step: &Step) -> Option<Vec<u8>> {
        let mut next = state.clone();
        match step {
            Step::Put(value) => next.push(*value),
            Step::Take => drop(next.remove(0)),
        }
        Some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("it has three places", |_, state| state.len() <= 3);
    }
}

struct Ring {
    places: [u8; 3],
    first: usize,
    count: usize,
    /// The number of places before it goes round: three is right.
    size: usize,
}

impl Real<Queue> for Ring {
    fn step(&mut self, step: &Step) {
        match step {
            Step::Put(value) => {
                self.places[(self.first + self.count) % self.size] = *value;
                self.count += 1;
            }
            Step::Take => {
                self.first = (self.first + 1) % 3;
                self.count -= 1;
            }
        }
    }
    fn is_like(&self, state: &Vec<u8>) -> bool {
        let held: Vec<u8> = (0..self.count).map(|at| self.places[(self.first + at) % 3]).collect();
        held == *state
    }
}

fn ring(size: usize) -> impl Fn(&Vec<u8>) -> Ring {
    move |_| Ring { places: [0; 3], first: 0, count: 0, size }
}

#[test]
fn a_ring_that_is_right_is_like_its_model() {
    let report = compare(&Queue, &Search::default(), ring(3));
    assert_eq!((report.answer(), report.states), (Answer::Holds, 1 + 2 + 4 + 8));
}

#[test]
fn a_ring_that_goes_round_too_early_is_found() {
    let report = compare(&Queue, &Search::default(), ring(2));
    assert_eq!(report.broken[0].why, Why::Differs);
    let trace = report.broken[0].trace.as_ref().unwrap();
    // The third value goes where the first is, and that shows only if the two are not the same.
    let steps: Vec<Step> = trace.moves.iter().map(|it| it.0).collect();
    assert_eq!(steps, [Step::Put(1), Step::Put(1), Step::Put(1)]);
}

#[test]
fn a_real_thing_that_starts_in_another_way_is_found() {
    let begin = |_: &Vec<u8>| Ring { places: [7; 3], first: 0, count: 1, size: 3 };
    let report = compare(&Queue, &Search::default(), begin);
    assert_eq!((report.broken[0].why, report.broken[0].trace.as_ref().unwrap().moves.len()), (Why::Differs, 0));
}

#[test]
fn a_part_of_the_states_is_compared_as_a_part() {
    let search = Search { states: 4, ..Search::default() };
    assert_eq!(compare(&Queue, &search, ring(3)).answer(), Answer::Part);
}
