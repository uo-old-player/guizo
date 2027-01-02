// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

mod page;

use crate::{Check, Versions};
use std::cell::Cell;

type Sort = fn(&mut Vec<i32>);

const RIGHT: Sort = |list| list.sort();

fn with_faults() -> Versions<Sort> {
    Versions::of(RIGHT)
        .with("it does nothing", |_| {})
        .with("it is backwards", |list| list.sort_by(|a, b| b.cmp(a)))
        .with("it loses what is there twice", |list| {
            list.sort();
            list.dedup();
        })
}

fn sorted(list: &[i32], sort: &Sort) -> Vec<i32> {
    let mut list = list.to_vec();
    sort(&mut list);
    list
}

fn is_in_order(sort: &Sort) -> Result<(), String> {
    let list = sorted(&[3, 1, 2, 1], sort);
    if list.is_sorted() { Ok(()) } else { Err(format!("{list:?} is not in order")) }
}

fn keeps_all(sort: &Sort) -> Result<(), String> {
    let count = sorted(&[3, 1, 2, 1], sort).len();
    if count == 4 { Ok(()) } else { Err(format!("{count} of 4 are left")) }
}

fn does_not_fail_on_nothing(sort: &Sort) -> Result<(), String> {
    if sorted(&[], sort).is_empty() { Ok(()) } else { Err("there is something".to_string()) }
}

#[test]
fn a_fault_that_no_check_finds_is_named() {
    let report = with_faults().try_check(is_in_order);
    assert_eq!(report.missed, ["it loses what is there twice"]);
    assert_eq!((report.faults, report.found.len(), report.all_found()), (3, 2, false));
    assert_eq!(report.to_string(), "2 of 3 faults found\n  no check finds: it loses what is there twice");
}

#[test]
fn checks_that_find_every_fault_pass() {
    let report = with_faults().try_checks(&[("order", &is_in_order), ("count", &keeps_all)]);
    report.assert_all_found();
    let found: Vec<_> = report.found.iter().map(|it| (it.fault.as_str(), it.check.as_str())).collect();
    let expected =
        [("it does nothing", "order"), ("it is backwards", "order"), ("it loses what is there twice", "count")];
    assert_eq!(found, expected);
    assert_eq!(report.found[2].said, "3 of 4 are left");
    assert!(report.idle.is_empty());
}

#[test]
fn a_check_that_refuses_everything_shows_nothing() {
    let report = with_faults().try_check(|_| Err("no".to_string()));
    assert_eq!((report.found.len(), report.refused.len(), report.all_found()), (3, 1, false));
    assert_eq!(report.to_string(), "3 of 3 faults found\n  the check refuses the right version: no");
}

#[test]
fn a_check_that_finds_nothing_is_named() {
    let checks: [Check<Sort>; 3] =
        [("order", &is_in_order), ("nothing", &does_not_fail_on_nothing), ("count", &keeps_all)];
    let report = with_faults().try_checks(&checks);
    assert_eq!(report.idle, ["nothing"]);
    assert!(report.all_found(), "it is no fault of the checks");
    assert_eq!(report.to_string(), "3 of 3 faults found\n  nothing finds no fault of these");
}

#[test]
fn a_fault_that_is_found_by_chance_is_told_apart() {
    let versions = |words: &str| Versions::of(RIGHT).with_words("it empties the list", words, Vec::clear);
    let checks: [Check<Sort>; 2] = [
        ("count", &keeps_all),
        ("last", &|sort| match sorted(&[2, 1], sort).last() {
            Some(2) => Ok(()),
            other => Err(format!("the last is {other:?}")),
        }),
    ];
    let report = versions("the last is").try_checks(&checks);
    assert!(report.all_found());
    assert_eq!((report.found[0].check.as_str(), report.found[0].said.as_str()), ("last", "the last is None"));
    let report = versions("not in order").try_checks(&checks);
    assert!(!report.all_found() && report.missed.is_empty() && report.found.is_empty());
    assert_eq!(
        report.to_string(),
        "0 of 1 faults found\n  found for another reason: it empties the list. count says: 0 of 4 are left"
    );
}

#[test]
fn without_faults_or_without_checks_nothing_is_shown() {
    assert!(!Versions::of(RIGHT).try_check(is_in_order).all_found());
    let report = with_faults().try_checks(&[]);
    assert_eq!((report.missed.len(), report.all_found()), (3, false));
}

#[test]
#[should_panic]
fn a_test_with_a_fault_that_got_through_ends() {
    with_faults().try_check(is_in_order).assert_all_found();
}

/// A counter with a field that names the fault, which is how a piece with state has versions.
#[derive(Default)]
struct Ticket {
    next: Cell<u32>,
    stands_still: bool,
}

impl Ticket {
    fn take(&self) -> u32 {
        let own = self.next.get();
        if !self.stands_still {
            self.next.set(own + 1);
        }
        own
    }
}

#[test]
fn a_piece_can_be_a_way_to_make_one() {
    type Make = fn() -> Ticket;
    let versions = Versions::of(Ticket::default as Make)
        .with("two get the same", || Ticket { stands_still: true, ..Ticket::default() })
        .with("it does not start at 0", || Ticket { next: Cell::new(1), ..Ticket::default() });
    // Each check has a new ticket, so none sees what another did.
    let check = |make: &Make| {
        let ticket = make();
        let taken = [ticket.take(), ticket.take()];
        if taken == [0, 1] { Ok(()) } else { Err(format!("{taken:?}")) }
    };
    versions.try_check(check).assert_all_found();
}

/// The library that tests tests is tested in the same way: `all_found` with each of its conditions left out.
#[test]
fn the_tests_of_this_library_find_its_own_faults() {
    type Judge = fn(&crate::Report) -> bool;
    let check = |judge: &Judge| {
        let good = with_faults().try_checks(&[("order", &is_in_order), ("count", &keeps_all)]);
        let cases = [
            ("a good report", good.clone(), true),
            ("a missed fault", with_faults().try_check(is_in_order), false),
            ("a refused version", with_faults().try_check(|_| Err(String::new())), false),
            ("no faults", Versions::of(RIGHT).try_check(is_in_order), false),
            (
                "another reason",
                Versions::of(RIGHT).with_words("empty", "order", Vec::clear).try_check(keeps_all),
                false,
            ),
        ];
        for (name, report, expected) in cases {
            if judge(&report) != expected {
                return Err(format!("wrong about {name}"));
            }
        }
        Ok(())
    };
    Versions::of(crate::Report::all_found as Judge)
        .with_words("it says yes to all", "a missed fault", |_| true)
        .with_words("it says no to all", "a good report", |_| false)
        .with_words("the right version may fail", "a refused version", |it| {
            it.faults > 0 && it.missed.is_empty() && it.elsewhere.is_empty()
        })
        .with_words("an empty list is fine", "no faults", |it| {
            it.missed.is_empty() && it.elsewhere.is_empty() && it.refused.is_empty()
        })
        .with_words("any reason will do", "another reason", |it| {
            it.faults > 0 && it.missed.is_empty() && it.refused.is_empty()
        })
        .try_check(check)
        .assert_all_found();
}
