// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Three ideas are after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// one limit of time for all tries, exact rates, and a limit on the keys that a limiter remembers. No code was taken.

//! `retry`: what a program needs to be a good client of something that fails at times.
//!
//! - `backoff`: tries again after waits that double, drawn at random so that many clients do not come back at once.
//! - `limiter`: at most so many calls in a time, for all or for each key.
//! - `pool`: connections that are used again, and never more of them than a limit.
//!
//! Time is that of `runtime::now`, or is given by the caller, so a test runs a day of waits at once with
//! `runtime::simulate`. No function panics on what a caller gives it.

pub mod backoff;
pub mod limiter;
pub mod pool;

pub use backoff::{again, again_blocking, random_seed, Failure, GaveUp, Policy, Waits, Why};
pub use limiter::{Limit, Limiter, Limiters, Take};
pub use pool::{Config, Held, Pool, PoolError};

#[cfg(test)]
mod tests;
