// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use crate::{again, again_blocking, Config, Failure, GaveUp, Held, Limit, Limiter, Limiters, Policy, Pool, PoolError, Take, Why};
use runtime::simulate::{every_order, simulate, Orders};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

const fn seconds(count: u64) -> Duration {
    Duration::from_secs(count)
}

const fn millis(count: u64) -> Duration {
    Duration::from_millis(count)
}

// ---- backoff -------------------------------------------------------------------------------------------------

#[test]
fn the_waits_double_up_to_the_longest_and_the_tries_end() {
    let mut waits = Policy::new(8, seconds(1)).longest(seconds(10)).without_spread().waits(0);
    for expected in [1, 2, 4, 8, 10, 10, 10] {
        assert_eq!(waits.next(Duration::ZERO, None), Ok(seconds(expected)));
    }
    assert_eq!(waits.tries(), 8);
    assert_eq!(waits.next(Duration::ZERO, None), Err(Why::Tries));
    assert_eq!(Policy::new(0, seconds(1)).waits(0).next(Duration::ZERO, None), Err(Why::Tries));
}

#[test]
fn a_wait_is_drawn_from_zero_to_the_whole_of_it() {
    let policy = Policy::new(2, seconds(1));
    let mut sum = 0;
    let (mut least, mut most) = (u128::MAX, 0);
    for seed in 0..20_000 {
        let wait = policy.waits(seed).next(Duration::ZERO, None).unwrap().as_nanos();
        assert_eq!(policy.waits(seed).next(Duration::ZERO, None).unwrap().as_nanos(), wait);
        sum += wait;
        least = least.min(wait);
        most = most.max(wait);
    }
    assert!(least < 1_000_000 && most > 999_000_000 && most <= 1_000_000_000, "{least} to {most}");
    let mean = sum / 20_000;
    assert!((490_000_000..510_000_000).contains(&mean), "{mean}");
    let none = Policy::new(2, Duration::ZERO).waits(1).next(Duration::ZERO, None);
    assert_eq!(none, Ok(Duration::ZERO));
}

#[test]
fn no_number_is_too_large() {
    let mut waits = Policy::new(u32::MAX, Duration::MAX).longest(Duration::MAX).waits(3);
    for _ in 0..100 {
        assert!(waits.next(Duration::MAX, None).is_ok());
    }
    let mut waits = Policy::new(u32::MAX, seconds(1)).longest(Duration::MAX).within(seconds(9)).waits(3);
    assert_eq!(waits.next(Duration::MAX, Some(Duration::MAX)), Err(Why::Time));
}

#[test]
fn what_the_other_side_asks_for_is_kept_or_ends_the_tries() {
    let mut waits = Policy::new(9, seconds(1)).longest(seconds(60)).waits(5);
    assert_eq!(waits.next(Duration::ZERO, Some(seconds(60))), Ok(seconds(60)));
    assert_eq!(waits.next(Duration::ZERO, Some(seconds(61))), Err(Why::Asked(seconds(61))));
    assert_eq!(waits.tries(), 2);
}

#[test]
fn a_call_that_fails_twice_is_made_three_times_and_takes_the_waits() {
    let run = async {
        let began = runtime::now();
        let policy = Policy::new(5, seconds(3600)).longest(seconds(86_400)).without_spread();
        let said = again(&policy, 0, async |attempt| if attempt < 3 { Err(Failure::Again("busy")) } else { Ok(attempt) }).await;
        (said, runtime::now() - began)
    };
    assert_eq!(simulate(1, run), Ok((Ok(3), seconds(3 * 3600))));
}

#[test]
fn a_failure_for_good_is_not_tried_again() {
    let calls = Cell::new(0);
    let said: Result<(), GaveUp<&str>> = again_blocking(&Policy::new(5, seconds(3600)), 0, |_| {
        calls.set(calls.get() + 1);
        Err(Failure::Never("no such account"))
    });
    assert_eq!(said, Err(GaveUp { error: "no such account", tries: 1, why: Why::Never }));
    assert_eq!(calls.get(), 1);
    assert_eq!(said.unwrap_err().to_string(), "no such account (after 1 try)");
    let said: Result<(), GaveUp<&str>> = again_blocking(&Policy::new(3, Duration::ZERO), 0, |_| Err(Failure::Again("busy")));
    assert_eq!(said.unwrap_err().to_string(), "busy (after 3 tries)");
}

#[test]
fn no_try_starts_after_the_time_of_the_policy() {
    // Each try takes 4 s, and the waits are 1, 2 and 4: tries start at 0, 5 and 11, and the next would at 19.
    let run = async {
        let began = runtime::now();
        let starts = RefCell::new(Vec::new());
        let policy = Policy::new(100, seconds(1)).within(seconds(18)).without_spread();
        let said: Result<(), GaveUp<&str>> = again(&policy, 0, async |_| {
            starts.borrow_mut().push((runtime::now() - began).as_secs());
            runtime::sleep(seconds(4)).await;
            Err(Failure::Again("slow"))
        })
        .await;
        (said, starts.into_inner(), (runtime::now() - began).as_secs())
    };
    // A try that starts just in time still starts.
    let exact = Policy::new(9, seconds(1)).within(seconds(1)).without_spread();
    assert_eq!(exact.waits(0).next(Duration::ZERO, None), Ok(seconds(1)));
    let gave_up = GaveUp { error: "slow", tries: 3, why: Why::Time };
    assert_eq!(simulate(1, run), Ok((Err(gave_up), vec![0, 5, 11], 15)));
}

#[test]
fn a_random_seed_is_another_one_each_time() {
    assert_ne!(crate::random_seed(), crate::random_seed());
}

// ---- limiter -------------------------------------------------------------------------------------------------

#[test]
fn a_burst_comes_at_once_and_then_the_rate() {
    let start = Instant::now();
    let mut limiter = Limiter::new(Limit::new(3, seconds(1), 2).unwrap(), start);
    assert_eq!(limiter.take(start, 1), Ok(()));
    assert_eq!(limiter.take(start, 1), Ok(()));
    let third = Duration::from_nanos(333_333_334);
    assert_eq!(limiter.take(start, 1), Err(Take::Wait(third)));
    assert_eq!(limiter.take(start + third - Duration::from_nanos(1), 1), Err(Take::Wait(Duration::from_nanos(1))));
    assert_eq!(limiter.take(start + third, 1), Ok(()));
    assert_eq!(limiter.take(start + seconds(9), 3), Err(Take::Never));
    assert_eq!(limiter.take(start + seconds(9), 2), Ok(()));
    // A clock that goes back gives nothing for free.
    assert!(limiter.take(start, 1).is_err());
}

#[test]
fn three_a_second_are_three_a_second_after_a_year() {
    let start = Instant::now();
    let mut limiter = Limiter::new(Limit::new(3, seconds(1), 1).unwrap(), start);
    let mut now = start;
    for _ in 0..30_000 {
        now += limiter.reserve(now, 1, seconds(1)).unwrap();
    }
    // The first came at once, so the last came 29,999 thirds of a second later. Rounding would add up to more.
    assert_eq!((now - start).as_nanos(), (29_999u128 * 1_000_000_000).div_ceil(3));
}

#[test]
fn a_limit_that_makes_no_sense_is_refused_and_a_large_one_is_not() {
    assert_eq!(Limit::new(0, seconds(1), 1), None);
    assert_eq!(Limit::new(1, Duration::ZERO, 1), None);
    assert_eq!(Limit::new(1, seconds(1), 0), None);
    assert_eq!(Limit::new(1, Duration::MAX, 1), None);
    let start = Instant::now();
    let limit = Limit::new(u32::MAX, seconds(u64::from(u32::MAX)), u32::MAX).unwrap();
    let mut limiter = Limiter::new(limit, start);
    assert_eq!(limiter.take(start, u32::MAX), Ok(()));
    assert_eq!(limiter.take(start, 1), Err(Take::Wait(seconds(1))));
    for _ in 0..100 {
        let _ = limiter.reserve(start, u32::MAX, Duration::MAX);
    }
}

#[test]
fn the_limiter_agrees_with_a_bucket_that_is_counted_drop_by_drop() {
    // The bucket is counted in parts of a millisecond, `period` of them for one call.
    let mut state = 11u64;
    let mut draw = |below: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % below
    };
    for _ in 0..300 {
        let (count, period, burst) = (1 + draw(7), 1 + draw(50), 1 + draw(6));
        let start = Instant::now();
        let mut limiter = Limiter::new(Limit::new(count as u32, millis(period), burst as u32).unwrap(), start);
        let (mut bucket, mut now) = (burst * period, start);
        for _ in 0..200 {
            let passed = draw(2 * period);
            now += millis(passed);
            bucket = (bucket + passed * count).min(burst * period);
            let calls = 1 + draw(burst);
            let enough = bucket >= calls * period;
            assert_eq!(limiter.take(now, calls as u32).is_ok(), enough, "{count} in {period}, {burst} at once");
            if enough {
                bucket -= calls * period;
            }
        }
    }
}

#[test]
fn a_reserved_turn_comes_in_order_and_not_too_late() {
    let start = Instant::now();
    let mut limiter = Limiter::new(Limit::new(1, seconds(1), 1).unwrap(), start);
    assert_eq!(limiter.reserve(start, 1, seconds(2)), Ok(Duration::ZERO));
    assert_eq!(limiter.reserve(start, 1, seconds(2)), Ok(seconds(1)));
    assert_eq!(limiter.reserve(start, 1, seconds(2)), Ok(seconds(2)));
    assert_eq!(limiter.reserve(start, 1, seconds(2)), Err(Take::Wait(seconds(3))));
    // The refused one took nothing.
    assert_eq!(limiter.reserve(start, 1, seconds(3)), Ok(seconds(3)));
}

#[test]
fn each_key_has_its_own_limit_and_the_keys_have_one() {
    let start = Instant::now();
    let mut limiters = Limiters::new(Limit::new(1, seconds(1), 1).unwrap(), 2, start);
    assert_eq!(limiters.take(start, "a", 1), Ok(()));
    assert_eq!(limiters.take(start + millis(500), "b", 1), Ok(()));
    assert_eq!(limiters.take(start + millis(500), "a", 1), Err(Take::Wait(millis(500))));
    assert_eq!(limiters.take(start + millis(500), "c", 1), Err(Take::Full));
    assert_eq!(limiters.take(start + millis(500), "c", 2), Err(Take::Never));
    assert_eq!(limiters.len(), 2);
    // At one second the first is full again, and is forgotten for the new one.
    assert_eq!(limiters.take(start + seconds(1), "c", 1), Ok(()));
    assert_eq!(limiters.len(), 2);
    assert_eq!(limiters.take(start + seconds(1), "b", 1), Err(Take::Wait(millis(500))));
    assert_eq!(limiters.take(start + seconds(1), "a", 1), Err(Take::Full));
}

// ---- pool ---------------------------------------------------------------------------------------------------

/// Counts how many there are at one time, and the most there ever were.
#[derive(Default)]
struct Count {
    now: Cell<usize>,
    most: Cell<usize>,
    made: Cell<usize>,
}

struct Connection(Rc<Count>);

impl Connection {
    fn new(count: &Rc<Count>) -> Connection {
        count.now.set(count.now.get() + 1);
        count.most.set(count.most.get().max(count.now.get()));
        count.made.set(count.made.get() + 1);
        Connection(count.clone())
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        self.0.now.set(self.0.now.get() - 1);
    }
}

const TWO: Config = Config { most: 2, wait: seconds(10), rest: seconds(60) };

async fn take(pool: &Pool<Connection>, count: &Rc<Count>) -> Result<Held<Connection>, PoolError<&'static str>> {
    let count = count.clone();
    pool.get(async move || Ok(Connection::new(&count))).await
}

#[test]
fn there_are_never_more_than_the_most_in_any_order() {
    let ended = every_order(200_000, || async {
        let count = Rc::new(Count::default());
        let pool = Pool::new(TWO);
        let tasks: Vec<_> = (0..4)
            .map(|_| {
                let (pool, count) = (pool.clone(), count.clone());
                runtime::spawn(async move {
                    let held = take(&pool, &count).await.unwrap();
                    runtime::yield_now().await;
                    drop(held);
                })
            })
            .collect();
        for task in tasks {
            task.await.unwrap();
        }
        count.most.get() <= 2 && pool.open() == (0, count.now.get())
    });
    assert!(matches!(ended, Orders::Every(runs) if runs > 100), "{ended:?}");
}

#[test]
fn a_task_that_stops_waiting_loses_no_turn_in_any_order() {
    let ended = every_order(200_000, || async {
        let count = Rc::new(Count::default());
        let pool = Pool::new(Config { most: 1, ..TWO });
        let held = take(&pool, &count).await.unwrap();
        let waits = |hold: bool| {
            let (pool, count) = (pool.clone(), count.clone());
            runtime::spawn(async move {
                let held = take(&pool, &count).await.unwrap();
                if hold {
                    runtime::yield_now().await;
                }
                drop(held);
            })
        };
        let (first, second) = (waits(true), waits(false));
        runtime::yield_now().await;
        drop(held);
        // Its turn may have come already, and nobody will take it.
        first.abort();
        let _ = first.await;
        second.await.unwrap();
        pool.open() == (0, 1) && count.made.get() == 1
    });
    assert!(matches!(ended, Orders::Every(runs) if runs >= 5), "{ended:?}");
}

#[test]
fn a_connection_is_used_again_until_it_rested_too_long() {
    let run = async {
        let count = Rc::new(Count::default());
        let pool = Pool::new(TWO);
        drop(take(&pool, &count).await.unwrap());
        runtime::sleep(seconds(60)).await;
        drop(take(&pool, &count).await.unwrap());
        assert_eq!((count.made.get(), pool.open()), (1, (0, 1)));
        runtime::sleep(seconds(61)).await;
        let held = take(&pool, &count).await.unwrap();
        assert_eq!((count.made.get(), count.now.get(), pool.open()), (2, 1, (1, 0)));
        held.discard();
        assert_eq!((count.now.get(), pool.open()), (0, (0, 0)));
    };
    assert_eq!(simulate(3, run), Ok(()));
}

#[test]
fn a_wait_has_an_end_and_a_failure_gives_the_turn_back() {
    let run = async {
        let count = Rc::new(Count::default());
        let pool = Pool::new(Config { most: 1, ..TWO });
        let failed = pool.get(async || Err::<Connection, _>("refused")).await;
        assert_eq!(failed.err(), Some(PoolError::Make("refused")));
        assert_eq!(pool.open(), (0, 0));
        let held = take(&pool, &count).await.unwrap();
        let began = runtime::now();
        assert_eq!(take(&pool, &count).await.err(), Some(PoolError::TimedOut));
        assert_eq!(runtime::now() - began, seconds(10));
        drop(held);
        assert!(take(&pool, &count).await.is_ok());
        assert_eq!(count.made.get(), 1);
    };
    assert_eq!(simulate(3, run), Ok(()));
}

#[test]
fn a_closed_pool_tells_everyone_and_keeps_nothing() {
    let run = async {
        let count = Rc::new(Count::default());
        let pool = Pool::new(TWO);
        let (one, two) = (take(&pool, &count).await.unwrap(), take(&pool, &count).await.unwrap());
        let waits = {
            let (pool, count) = (pool.clone(), count.clone());
            runtime::spawn(async move { take(&pool, &count).await.err() })
        };
        runtime::sleep(seconds(1)).await;
        drop(one);
        // The turn of the first went to the task in line, which has it now or soon.
        runtime::sleep(seconds(1)).await;
        assert_eq!(waits.await.unwrap(), None);
        let waits = {
            let (pool, count) = (pool.clone(), count.clone());
            let third = take(&pool, &count).await.unwrap();
            runtime::spawn(async move {
                let said = take(&pool, &count).await.err();
                drop(third);
                said
            })
        };
        runtime::sleep(seconds(1)).await;
        pool.close();
        assert_eq!(waits.await.unwrap(), Some(PoolError::Closed));
        drop(two);
        assert_eq!((count.now.get(), pool.open()), (0, (0, 0)));
        assert_eq!(take(&pool, &count).await.err(), Some(PoolError::Closed));
    };
    assert_eq!(simulate(3, run), Ok(()));
}
