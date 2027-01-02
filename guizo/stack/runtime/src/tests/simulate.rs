// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project on the executor of stack/runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::simulate::{every_order, replay, simulate, Orders, Stopped};
use crate::{join_all, now, select, sleep, spawn, timeout, yield_now, Either, Elapsed};

/// Two tasks that read a number, give way and write it back with one more. Gives what is there at the end.
async fn lost_update() -> u32 {
    let count = Rc::new(Cell::new(0));
    let mut tasks = Vec::new();
    for _ in 0..2 {
        let count = Rc::clone(&count);
        tasks.push(spawn(async move {
            let read = count.get();
            yield_now().await;
            count.set(read + 1);
        }));
    }
    for task in tasks {
        let _ = task.await;
    }
    count.get()
}

/// The orders in which `tasks` tasks take two steps each, as every_order goes through them.
fn traces(tasks: usize) -> (Orders, BTreeSet<Vec<usize>>) {
    let seen = Rc::new(RefCell::new(BTreeSet::new()));
    let found = every_order(1_000_000, || {
        let seen = Rc::clone(&seen);
        async move {
            let trace = Rc::new(RefCell::new(Vec::new()));
            let mut handles = Vec::new();
            for task in 0..tasks {
                let trace = Rc::clone(&trace);
                handles.push(spawn(async move {
                    trace.borrow_mut().push(task);
                    yield_now().await;
                    trace.borrow_mut().push(task);
                }));
            }
            for handle in handles {
                let _ = handle.await;
            }
            seen.borrow_mut().insert(trace.borrow().clone());
            true
        }
    });
    let seen = seen.borrow().clone();
    (found, seen)
}

#[test]
fn a_day_passes_at_once() {
    let real = Instant::now();
    let day = Duration::from_secs(24 * 60 * 60);
    let passed = simulate(0, async move {
        let start = now();
        sleep(day).await;
        now().duration_since(start)
    });
    assert_eq!(passed, Ok(day));
    assert!(real.elapsed() < Duration::from_secs(30));
}

#[test]
fn the_faster_one_wins_with_every_seed() {
    for seed in 0..50 {
        let winner = simulate(seed, async {
            let first = async {
                sleep(Duration::from_millis(40)).await;
                "primary"
            };
            let second = async {
                sleep(Duration::from_millis(10)).await;
                "replica"
            };
            match select(first, second).await {
                Either::Left(name) => name,
                Either::Right(name) => name,
            }
        });
        assert_eq!(winner, Ok("replica"));
    }
}

#[test]
fn a_limit_of_time_is_of_the_simulated_time() {
    let ended = simulate(3, async {
        let late = timeout(Duration::from_secs(10), sleep(Duration::from_secs(11))).await;
        let early = timeout(Duration::from_secs(10), sleep(Duration::from_secs(9))).await;
        (late, early)
    });
    assert_eq!(ended, Ok((Err(Elapsed), Ok(()))));
}

#[test]
fn the_same_seed_gives_the_same_run() {
    let run = |seed| {
        simulate(seed, async {
            let trace = Rc::new(RefCell::new(Vec::new()));
            let mut tasks = Vec::new();
            for task in 0..6 {
                let trace = Rc::clone(&trace);
                tasks.push(spawn(async move { trace.borrow_mut().push(task) }));
            }
            let _ = join_all(tasks).await;
            let trace = trace.borrow().clone();
            trace
        })
    };
    let mut different = BTreeSet::new();
    for seed in 0..20 {
        let trace = run(seed).unwrap();
        assert_eq!(run(seed), Ok(trace.clone()));
        different.insert(trace);
    }
    assert!(different.len() > 10);
}

#[test]
fn no_order_is_left_out() {
    // Two tasks of two steps have 4! / (2! 2!) orders, and three have 6! / (2! 2! 2!).
    let (two, seen) = traces(2);
    assert!(matches!(two, Orders::Every(_)));
    assert_eq!(seen.len(), 6);
    let (three, seen) = traces(3);
    assert!(matches!(three, Orders::Every(_)));
    assert_eq!(seen.len(), 90);
}

#[test]
fn a_lost_update_is_found_and_runs_again() {
    let Orders::Broken(broken) = every_order(10_000, || async { lost_update().await == 2 }) else {
        panic!("the update that was lost was not found");
    };
    assert_eq!(broken.stopped, None);
    assert_eq!(replay(&broken.order, lost_update()), Ok(1));
}

#[test]
fn a_right_program_holds_in_every_order() {
    let found = every_order(1_000_000, || async {
        let count = Rc::new(Cell::new(0));
        let mut tasks = Vec::new();
        for _ in 0..3 {
            let count = Rc::clone(&count);
            tasks.push(spawn(async move {
                yield_now().await;
                count.set(count.get() + 1);
            }));
        }
        for task in tasks {
            let _ = task.await;
        }
        count.get() == 3
    });
    assert!(matches!(found, Orders::Every(runs) if runs > 1));
}

#[test]
fn tasks_that_wait_for_each_other_are_stuck() {
    let found = every_order(100, || async {
        std::future::pending::<()>().await;
        true
    });
    let Orders::Broken(broken) = found else { panic!("nothing was stuck") };
    assert_eq!((broken.stopped, broken.runs), (Some(Stopped::Stuck), 1));
}

#[test]
fn a_task_that_never_waits_for_long_is_stopped() {
    let ended = simulate(0, async {
        loop {
            yield_now().await;
        }
    });
    let ended: Result<(), Stopped> = ended;
    assert_eq!(ended, Err(Stopped::Endless));
}

#[test]
fn the_limit_of_the_runs_is_said() {
    assert_eq!(every_order(1, || async { lost_update().await > 0 }), Orders::Part(1));
}
