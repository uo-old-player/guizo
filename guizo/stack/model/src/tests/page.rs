// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The example of the page of this library, which has to be the same text. The tests run from `guizo/stack`.

use crate::{Model, Promises, check};

/// Two people take 5 from one account. Each looks at what is there, and then writes what is left.
struct Account;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Now {
    money: i32,
    seen: [Option<i32>; 2],
    paid: [bool; 2],
}

#[derive(Debug)]
enum Step {
    Look(usize),
    Take(usize),
}

impl Model for Account {
    type State = Now;
    type Step = Step;
    fn starts(&self) -> Vec<Now> {
        vec![Now { money: 10, seen: [None; 2], paid: [false; 2] }]
    }
    fn steps(&self, _: &Now, steps: &mut Vec<Step>) {
        steps.extend([Step::Look(0), Step::Take(0), Step::Look(1), Step::Take(1)]);
    }
    fn after(&self, now: &Now, step: &Step) -> Option<Now> {
        let mut next = now.clone();
        match *step {
            Step::Look(who) if now.seen[who].is_none() => next.seen[who] = Some(now.money),
            Step::Take(who) if !now.paid[who] => {
                next.money = now.seen[who]? - 5;
                next.paid[who] = true;
            }
            _ => return None,
        }
        Some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("no payment is lost", |_, now| now.paid != [true; 2] || now.money == 0);
    }
    fn may_end(&self, now: &Now) -> bool {
        now.paid == [true; 2]
    }
}

fn main() {
    println!("{}", check(&Account));
}

// The page ends here.

#[test]
fn the_page_has_this_example_and_what_it_says() {
    main();
    let page = std::fs::read_to_string("model/README.md").expect("run the tests from guizo/stack");
    let code = include_str!("page.rs");
    let code = &code[code.find("/// Two people").unwrap()..code.find("\n// The page ends here.").unwrap()];
    assert!(page.contains(code), "{code}");
    let said = check(&Account).to_string();
    assert!(page.contains(&said), "{said}");
}
