// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A message that is sent again until it is confirmed, over a wire that loses things.

use crate::{Answer, Model, Promises, Search, Why, check};

struct Wire {
    /// Whether who receives remembers what it has.
    remembers: bool,
    /// Whether a message that is sent again and again arrives once, and a confirmation too.
    lets_through: bool,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
struct Now {
    message: bool,
    confirmation: bool,
    has_it: bool,
    handed_over: u8,
    confirmed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Step {
    Send,
    LoseMessage,
    Receive,
    LoseConfirmation,
    Confirmed,
}

impl Model for Wire {
    type State = Now;
    type Step = Step;
    fn starts(&self) -> Vec<Now> {
        vec![Now::default()]
    }
    fn steps(&self, now: &Now, steps: &mut Vec<Step>) {
        if !now.confirmed && !now.message {
            steps.push(Step::Send);
        }
        if now.message {
            steps.extend([Step::LoseMessage, Step::Receive]);
        }
        if now.confirmation {
            steps.extend([Step::LoseConfirmation, Step::Confirmed]);
        }
    }
    fn after(&self, now: &Now, step: &Step) -> Option<Now> {
        let mut next = now.clone();
        match step {
            Step::Send => next.message = true,
            Step::LoseMessage => next.message = false,
            Step::Receive => {
                next.message = false;
                next.confirmation = true;
                if !(self.remembers && now.has_it) {
                    // More than three times is as bad as three.
                    next.handed_over = (now.handed_over + 1).min(3);
                }
                next.has_it = true;
            }
            Step::LoseConfirmation => next.confirmation = false,
            Step::Confirmed => {
                next.confirmation = false;
                next.confirmed = true;
            }
        }
        Some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("it is handed over once", |_, now| now.handed_over <= 1);
        all.always("what is confirmed was handed over", |_, now| !now.confirmed || now.handed_over > 0);
        all.stays_possible("it can be confirmed", |_, now| now.confirmed);
        all.in_the_end("it is confirmed", |_, now| now.confirmed);
        all.settles("the wire gets quiet", |_, now| !now.message && !now.confirmation);
        all.weakly_fair(|_, step| *step == Step::Send);
        if self.lets_through {
            all.strongly_fair(|_, step| *step == Step::Receive);
            all.strongly_fair(|_, step| *step == Step::Confirmed);
        }
    }
    fn may_end(&self, now: &Now) -> bool {
        now.confirmed
    }
}

#[test]
fn who_remembers_gets_it_once_and_in_the_end() {
    check(&Wire { remembers: true, lets_through: true }).assert_holds();
}

#[test]
fn who_does_not_remember_gets_it_twice() {
    let report = check(&Wire { remembers: false, lets_through: true });
    assert_eq!(report.answer(), Answer::Broken);
    assert_eq!(report.broken[0].promise, "it is handed over once");
    let steps: Vec<Step> = report.broken[0].trace.as_ref().unwrap().moves.iter().map(|it| it.0).collect();
    assert_eq!(steps, [Step::Send, Step::Receive, Step::Send, Step::Receive]);
}

#[test]
fn a_wire_that_lets_nothing_through_never_confirms() {
    let report = Search { every: true, ..Search::default() }.check(&Wire { remembers: true, lets_through: false });
    let found: Vec<_> = report.broken.iter().map(|it| (it.promise, it.why)).collect();
    assert_eq!(found, [("it is confirmed", Why::GoesRound), ("the wire gets quiet", Why::GoesRound)]);
    let trace = report.broken[0].trace.as_ref().unwrap();
    // It is sent and lost, for ever.
    let round: Vec<Step> = trace.moves[trace.round.unwrap()..].iter().map(|it| it.0).collect();
    assert_eq!(round, [Step::Send, Step::LoseMessage]);
}
