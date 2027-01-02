// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! At most so many calls in a time.
//!
//! A limiter is a bucket that holds `burst` units and gets `count` of them back in each `period`, evenly. It keeps one
//! number, the time at which the bucket is full again, which is the generic cell rate algorithm of networks (ITU-T
//! I.371). That time is counted in parts of a nanosecond, one for each unit of `count`, so three calls a second are
//! three, and no rounding adds up.

use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// A rate, and how much may come at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limit {
    count: u128,
    period: u128,
    burst: u32,
}

impl Limit {
    /// `count` calls in each `period`, of which `burst` may come at once. Nothing if one of the three is zero, or a
    /// period is longer than 136 years.
    pub fn new(count: u32, period: Duration, burst: u32) -> Option<Limit> {
        let whole = count > 0 && burst > 0 && !period.is_zero() && period.as_secs() <= u64::from(u32::MAX);
        whole.then(|| Limit { count: u128::from(count), period: period.as_nanos(), burst })
    }

    /// The parts of time that `calls` calls use up.
    fn cost(&self, calls: u32) -> u128 {
        u128::from(calls) * self.period
    }

    /// Takes `calls` calls at `now` from a bucket that is full again at `full`, both in parts of time. Gives the new
    /// `full` and the time to wait.
    fn take(&self, full: u128, now: u128, calls: u32, longest: Duration) -> Result<(u128, Duration), Take> {
        if calls > self.burst {
            return Err(Take::Never);
        }
        let after = full.max(now).saturating_add(self.cost(calls));
        let early = after.saturating_sub(now.saturating_add(self.cost(self.burst)));
        let wait = duration(early.div_ceil(self.count));
        if wait > longest { Err(Take::Wait(wait)) } else { Ok((after, wait)) }
    }

    /// The parts of time from `start` to `now`.
    fn parts(&self, start: Instant, now: Instant) -> u128 {
        now.saturating_duration_since(start).as_nanos().saturating_mul(self.count)
    }
}

fn duration(nanos: u128) -> Duration {
    let seconds = u64::try_from(nanos / 1_000_000_000).unwrap_or(u64::MAX);
    Duration::new(seconds, (nanos % 1_000_000_000) as u32)
}

/// Why nothing was taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Take {
    /// This much later there is enough, if nobody else takes it.
    Wait(Duration),
    /// More was asked for than may ever come at once.
    Never,
    /// The limiter remembers as many keys as it may, and none of them can be forgotten yet.
    Full,
}

/// One limit for all calls.
#[derive(Clone, Debug)]
pub struct Limiter {
    limit: Limit,
    start: Instant,
    full: u128,
}

impl Limiter {
    /// A bucket that is full at `now`. In a program with tasks that is `runtime::now()`.
    pub fn new(limit: Limit, now: Instant) -> Limiter {
        Limiter { limit, start: now, full: 0 }
    }

    /// Takes `calls` calls if they may come now, and otherwise takes nothing.
    pub fn take(&mut self, now: Instant, calls: u32) -> Result<(), Take> {
        self.reserve(now, calls, Duration::ZERO).map(|_| ())
    }

    /// Takes `calls` calls that may come within `longest`, and says how long to wait before they do. Who asks first
    /// has the earlier turn. If the wait would be longer, nothing is taken.
    pub fn reserve(&mut self, now: Instant, calls: u32, longest: Duration) -> Result<Duration, Take> {
        let (full, wait) = self.limit.take(self.full, self.limit.parts(self.start, now), calls, longest)?;
        self.full = full;
        Ok(wait)
    }
}

/// The same limit for each key, such as an address or an account, apart from the others.
#[derive(Clone, Debug)]
pub struct Limiters<K> {
    limit: Limit,
    start: Instant,
    most: usize,
    /// With a seed drawn at random: strangers may choose the keys.
    full: HashMap<K, u128, RandomState>,
    /// Before this time no key can be forgotten.
    look_again: u128,
}

impl<K: Hash + Eq> Limiters<K> {
    /// Remembers `most` keys at most, so that strangers with many names can't fill the memory.
    pub fn new(limit: Limit, most: usize, now: Instant) -> Limiters<K> {
        Limiters { limit, start: now, most, full: HashMap::with_hasher(RandomState::new()), look_again: 0 }
    }

    /// Takes `calls` calls for `key` if they may come now, and otherwise takes nothing.
    pub fn take(&mut self, now: Instant, key: K, calls: u32) -> Result<(), Take> {
        let now = self.limit.parts(self.start, now);
        let known = self.full.get(&key).copied();
        let (full, _) = self.limit.take(known.unwrap_or(0), now, calls, Duration::ZERO)?;
        if known.is_none() && self.full.len() >= self.most {
            self.forget(now);
            if self.full.len() >= self.most {
                return Err(Take::Full);
            }
        }
        self.full.insert(key, full);
        Ok(())
    }

    /// How many keys it remembers.
    pub fn len(&self) -> usize {
        self.full.len()
    }

    pub fn is_empty(&self) -> bool {
        self.full.is_empty()
    }

    /// Forgets the keys whose bucket is full: a new one is the same. It looks through all of them only when one can
    /// be, so a flood of new keys does not make each call slow.
    fn forget(&mut self, now: u128) {
        if now < self.look_again {
            return;
        }
        self.full.retain(|_, full| *full > now);
        self.look_again = self.full.values().copied().min().unwrap_or(0);
    }
}
