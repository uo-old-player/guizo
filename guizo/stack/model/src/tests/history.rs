// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use crate::{Call, History, Object, Verdict};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

/// One number that can be read, written, and added to.
struct Cell;

#[derive(Clone, Copy, Debug)]
enum Ask {
    Read,
    Write(u32),
    Add,
}

impl Object for Cell {
    type State = u32;
    type Ask = Ask;
    type Answer = u32;
    fn start(&self) -> u32 {
        0
    }
    fn call(&self, state: &u32, ask: &Ask) -> (u32, u32) {
        match ask {
            Ask::Read => (*state, *state),
            Ask::Write(value) => (*value, 0),
            Ask::Add => (state + 1, *state),
        }
    }
}

/// A history from calls and the places where each begins and ends. An end of 99 never comes.
fn history(calls: &[(Ask, u32, usize, usize)]) -> History<Cell> {
    let mut history = History::new();
    let mut open: Vec<Option<Call>> = vec![None; calls.len()];
    for time in 0..20 {
        for (at, &(ask, answer, from, to)) in calls.iter().enumerate() {
            if from == time {
                open[at] = Some(history.begin(ask));
            }
            if to == time {
                history.end(open[at].unwrap(), answer);
            }
        }
    }
    history
}

#[test]
fn answers_that_one_order_explains() {
    // The read that began first ended last, so it may come after both.
    let calls = [(Ask::Read, 2, 0, 9), (Ask::Write(1), 0, 1, 2), (Ask::Write(2), 0, 3, 4)];
    assert_eq!(history(&calls).explain(&Cell, 100), Verdict::Order(vec![1, 2, 0]));
    history(&calls).assert_explained(&Cell);
    assert_eq!(History::new().explain(&Cell, 0), Verdict::Order(vec![]));
}

#[test]
fn a_read_of_what_was_there_before_is_not_explained() {
    // The write ended before the read began, and the read did not see it.
    let calls = [(Ask::Write(1), 0, 0, 1), (Ask::Read, 0, 2, 3)];
    assert_eq!(history(&calls).explain(&Cell, 100), Verdict::NoOrder(vec![0]));
    // Had they met, it would be fine.
    let calls = [(Ask::Write(1), 0, 0, 2), (Ask::Read, 0, 1, 3)];
    assert_eq!(history(&calls).explain(&Cell, 100), Verdict::Order(vec![1, 0]));
}

#[test]
fn a_call_that_did_not_end_took_effect_or_did_not() {
    for seen in [0, 1] {
        let calls = [(Ask::Write(1), 0, 0, 99), (Ask::Read, seen, 1, 2)];
        assert!(matches!(history(&calls).explain(&Cell, 100), Verdict::Order(_)), "{seen}");
    }
    // It can't be undone: who saw it once sees it after that.
    let calls = [(Ask::Write(1), 0, 0, 99), (Ask::Read, 1, 1, 2), (Ask::Read, 0, 3, 4)];
    assert!(matches!(history(&calls).explain(&Cell, 100), Verdict::NoOrder(_)));
    // Nor did it take effect before it began.
    let calls = [(Ask::Read, 1, 0, 1), (Ask::Write(1), 0, 2, 99)];
    assert!(matches!(history(&calls).explain(&Cell, 100), Verdict::NoOrder(_)));
}

#[test]
fn two_that_add_and_get_the_same_answer_are_found() {
    let calls = [(Ask::Add, 0, 0, 5), (Ask::Add, 0, 1, 6)];
    assert_eq!(history(&calls).explain(&Cell, 100), Verdict::NoOrder(vec![0]));
}

#[test]
fn a_search_that_met_its_limit_says_so() {
    let calls: Vec<_> = (0..10).map(|at| (Ask::Write(at), 0, 0, 1)).chain([(Ask::Read, 77, 2, 3)]).collect();
    assert_eq!(history(&calls).explain(&Cell, 50), Verdict::Part);
    assert!(matches!(history(&calls).explain(&Cell, 100_000), Verdict::NoOrder(_)));
}

#[test]
fn more_than_sixty_four_calls_have_room() {
    let calls: Vec<_> = (0..100).map(|_| (Ask::Add, 0, 0, 1)).collect();
    let mut long: History<Cell> = History::new();
    let open: Vec<Call> = calls.iter().map(|it| long.begin(it.0)).collect();
    for (at, call) in open.into_iter().enumerate() {
        long.end(call, at as u32);
    }
    assert_eq!(long.explain(&Cell, 100_000), Verdict::Order((0..100).collect()));
}

#[test]
fn what_threads_did_to_a_counter_is_explained() {
    let counter = AtomicU32::new(0);
    let history: Mutex<History<Cell>> = Mutex::new(History::new());
    std::thread::scope(|scope| {
        for _ in 0..3 {
            scope.spawn(|| {
                for _ in 0..5 {
                    let call = history.lock().unwrap().begin(Ask::Add);
                    let before = counter.fetch_add(1, Ordering::SeqCst);
                    history.lock().unwrap().end(call, before);
                }
            });
        }
    });
    let history = history.into_inner().unwrap();
    history.assert_explained(&Cell);
    assert_eq!(history.to_string().lines().count(), 15);
}
