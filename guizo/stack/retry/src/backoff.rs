// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The doubling of the waits, with a longest one, is that of stack/jobs/src/queue.rs of Open Rattle
// (https://github.com/openrattleorg/rattle, commit bb6e3cf11ffa11708186ffb9928490b528d508d2, Apache-2.0).

//! Trying again, with waits that double and are drawn at random.

use std::future::Future;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::time::{Duration, Instant};

/// How often to try, and how long to wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    tries: u32,
    first: Duration,
    longest: Duration,
    within: Option<Duration>,
    spread: bool,
}

impl Policy {
    /// At most `tries` tries in all, the first one counted, and one at least. The first wait is `first` at most, and
    /// each later one has twice that as its most, up to 30 seconds.
    pub fn new(tries: u32, first: Duration) -> Policy {
        Policy { tries: tries.max(1), first, longest: Duration::from_secs(30), within: None, spread: true }
    }

    /// No wait is longer than this. When the other side asks for a longer one, the tries end.
    pub fn longest(mut self, longest: Duration) -> Policy {
        self.longest = longest;
        self
    }

    /// No try starts later than this after the first one started. A try that runs is not cut short: put a
    /// `runtime::timeout` around what it does.
    pub fn within(mut self, within: Duration) -> Policy {
        self.within = Some(within);
        self
    }

    /// Waits the whole of each wait, and not a random part of it. Clients that failed together then come back
    /// together.
    pub fn without_spread(mut self) -> Policy {
        self.spread = false;
        self
    }

    /// The waits of one call, one after the other. The same seed gives the same waits.
    pub fn waits(&self, seed: u64) -> Waits {
        Waits { policy: *self, made: 1, state: seed }
    }
}

/// The waits between the tries of one call. It has no clock: the caller says how much time has passed.
#[derive(Clone, Debug)]
pub struct Waits {
    policy: Policy,
    made: u32,
    state: u64,
}

impl Waits {
    /// The tries so far, with the one that runs.
    pub fn tries(&self) -> u32 {
        self.made
    }

    /// How long to wait before the next try, or why there is none. `spent` is the time since the first try started,
    /// and `asked` is what the other side asked for, such as the `Retry-After` of HTTP: the wait is never shorter.
    pub fn next(&mut self, spent: Duration, asked: Option<Duration>) -> Result<Duration, Why> {
        if self.made >= self.policy.tries {
            return Err(Why::Tries);
        }
        let doublings = (self.made - 1).min(31);
        let most = self.policy.first.saturating_mul(1 << doublings).min(self.policy.longest);
        let mut wait = if self.policy.spread { self.part_of(most) } else { most };
        if let Some(asked) = asked {
            if asked > self.policy.longest {
                return Err(Why::Asked(asked));
            }
            wait = wait.max(asked);
        }
        if self.policy.within.is_some_and(|within| spent.saturating_add(wait) > within) {
            return Err(Why::Time);
        }
        self.made += 1;
        Ok(wait)
    }

    /// A time from zero to `most`, each as likely as the others.
    fn part_of(&mut self, most: Duration) -> Duration {
        // SplitMix64, by Sebastiano Vigna, in the public domain. It is no secret and needs to be none.
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        // Waits of more than 584 years are cut to that.
        let nanos = u64::try_from(most.as_nanos()).unwrap_or(u64::MAX);
        let part = (u128::from(z) * (u128::from(nanos) + 1)) >> 64;
        Duration::from_nanos(part as u64)
    }
}

/// How a try failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure<E> {
    /// Another try may do better.
    Again(E),
    /// The other side asked for this wait first.
    After(E, Duration),
    /// No other try will do better, or none is safe: a payment that may have gone through.
    Never(E),
}

/// Why there was no other try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The try said that another one makes no sense.
    Never,
    /// The tries of the policy are used up.
    Tries,
    /// The next one would start after the time of the policy.
    Time,
    /// The other side asked for this wait, which is longer than the policy allows.
    Asked(Duration),
}

/// The error of the last try.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GaveUp<E> {
    pub error: E,
    /// How many tries there were.
    pub tries: u32,
    pub why: Why,
}

impl<E: std::fmt::Display> std::fmt::Display for GaveUp<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tries = if self.tries == 1 { "try" } else { "tries" };
        write!(f, "{} (after {} {tries})", self.error, self.tries)
    }
}

impl<E: std::fmt::Debug + std::fmt::Display> std::error::Error for GaveUp<E> {}

/// What comes after a failure: a wait, or the end.
fn judge<E>(waits: &mut Waits, spent: Duration, failure: Failure<E>) -> Result<Duration, GaveUp<E>> {
    let (error, asked) = match failure {
        Failure::Again(error) => (error, None),
        Failure::After(error, asked) => (error, Some(asked)),
        Failure::Never(error) => return Err(GaveUp { error, tries: waits.tries(), why: Why::Never }),
    };
    waits.next(spent, asked).map_err(|why| GaveUp { error, tries: waits.tries(), why })
}

/// Calls `attempt` with 1, 2 and so on, until it is `Ok` or the policy ends the tries. The waits are those of
/// `runtime`, and other tasks go on.
pub async fn again<T, E, F, A>(policy: &Policy, seed: u64, mut attempt: A) -> Result<T, GaveUp<E>>
where
    A: FnMut(u32) -> F,
    F: Future<Output = Result<T, Failure<E>>>,
{
    let began = runtime::now();
    let mut waits = policy.waits(seed);
    loop {
        match attempt(waits.tries()).await {
            Ok(value) => return Ok(value),
            Err(failure) => {
                let spent = runtime::now().saturating_duration_since(began);
                let wait = judge(&mut waits, spent, failure)?;
                runtime::sleep(wait).await;
            }
        }
    }
}

/// The same for a program without tasks: this thread sleeps.
pub fn again_blocking<T, E>(policy: &Policy, seed: u64, mut attempt: impl FnMut(u32) -> Result<T, Failure<E>>) -> Result<T, GaveUp<E>> {
    let began = Instant::now();
    let mut waits = policy.waits(seed);
    loop {
        match attempt(waits.tries()) {
            Ok(value) => return Ok(value),
            Err(failure) => std::thread::sleep(judge(&mut waits, began.elapsed(), failure)?),
        }
    }
}

/// A seed that differs from one call and one process to the next, for `again`. It is not for a secret.
pub fn random_seed() -> u64 {
    RandomState::new().build_hasher().finish()
}
