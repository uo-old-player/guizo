// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The lock of Peterson for two workers (1981), whole and with one line missing or two changed about.

use crate::{Answer, Model, Promises, Search, Why, check};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fault {
    None,
    /// `flag[me] = true` is missing.
    NoFlag,
    /// `turn = other` is missing.
    NoTurn,
    /// `turn = other` comes before `flag[me] = true`.
    TurnFirst,
}

struct Lock {
    fault: Fault,
    fair: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Line {
    Out,
    Second,
    Waits,
    In,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Now {
    line: [Line; 2],
    flag: [bool; 2],
    turn: usize,
}

/// The worker that goes on by one line.
#[derive(Debug)]
struct Worker(usize);

impl Model for Lock {
    type State = Now;
    type Step = Worker;
    fn starts(&self) -> Vec<Now> {
        (0..2).map(|turn| Now { line: [Line::Out; 2], flag: [false; 2], turn }).collect()
    }
    fn steps(&self, _: &Now, steps: &mut Vec<Worker>) {
        steps.extend([Worker(0), Worker(1)]);
    }
    fn after(&self, now: &Now, &Worker(me): &Worker) -> Option<Now> {
        let other = 1 - me;
        let mut next = now.clone();
        let set_flag = |next: &mut Now| next.flag[me] = self.fault != Fault::NoFlag;
        let set_turn = |next: &mut Now| {
            if self.fault != Fault::NoTurn {
                next.turn = other;
            }
        };
        next.line[me] = match now.line[me] {
            Line::Out => {
                if self.fault == Fault::TurnFirst {
                    set_turn(&mut next)
                } else {
                    set_flag(&mut next)
                }
                Line::Second
            }
            Line::Second => {
                if self.fault == Fault::TurnFirst {
                    set_flag(&mut next)
                } else {
                    set_turn(&mut next)
                }
                Line::Waits
            }
            Line::Waits if now.flag[other] && now.turn == other => return None,
            Line::Waits => Line::In,
            Line::In => {
                next.flag[me] = false;
                Line::Out
            }
        };
        Some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("one at a time", |_, now| now.line != [Line::In; 2]);
        all.sometimes("the second gets in", |_, now| now.line[1] == Line::In);
        all.leads_to("who waits gets in", |_, now| now.line[0] == Line::Waits, |_, now| now.line[0] == Line::In);
        all.in_the_end("the first gets in", |_, now| now.line[0] == Line::In);
        if self.fair {
            all.weakly_fair(|_, step| step.0 == 0);
            all.weakly_fair(|_, step| step.0 == 1);
        }
    }
}

#[test]
fn the_whole_lock_holds() {
    let report = check(&Lock { fault: Fault::None, fair: true });
    report.assert_holds();
    assert_eq!(report.states, 20);
}

#[test]
fn a_lock_with_a_line_missing_lets_two_in() {
    for fault in [Fault::NoFlag, Fault::NoTurn, Fault::TurnFirst] {
        let report = check(&Lock { fault, fair: true });
        assert_eq!(report.answer(), Answer::Broken, "{fault:?}");
        let broken = &report.broken[0];
        assert_eq!((broken.promise, broken.why), ("one at a time", Why::Broken), "{fault:?}");
        let trace = broken.trace.as_ref().unwrap();
        // Each has to take three lines to be in, and no way does it in fewer steps.
        assert_eq!(trace.moves.len(), 6, "{fault:?}");
        assert_eq!(trace.last().line, [Line::In; 2]);
    }
}

#[test]
fn a_worker_that_is_never_let_go_on_does_not_get_in() {
    let report = check(&Lock { fault: Fault::None, fair: false });
    let broken = &report.broken[0];
    assert_eq!((broken.promise, broken.why), ("the first gets in", Why::GoesRound));
    let trace = broken.trace.as_ref().unwrap();
    let round = trace.round.unwrap();
    assert!(round < trace.moves.len());
    let before = if round == 0 { &trace.start } else { &trace.moves[round - 1].1 };
    assert_eq!(before, trace.last(), "it is a round");
    assert!(trace.moves[round..].iter().all(|(step, now)| step.0 == 1 && now.line[0] == Line::Out));
    assert!(report.to_string().contains("and from here on, again and again:"));
}

#[test]
fn all_that_a_missing_line_breaks_is_told() {
    let report = Search { every: true, ..Search::default() }.check(&Lock { fault: Fault::NoFlag, fair: true });
    assert_eq!(report.broken.len(), 1, "{report}");
}
