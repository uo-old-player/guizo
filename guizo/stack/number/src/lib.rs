// SPDX-License-Identifier: Apache-2.0
//
// Adapted from Open Rattle (https://github.com/openrattleorg/rattle), stack/number/src/lib.rt, commit
// 4f36dbef49b2921158e45ac58736b33c6f5cbd3e, under Apache-2.0.
// Modified by the Guizo project: an error for a text that is too long, and the errors have words.

// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Arbitrary-width signed integers and exact, scaled decimal arithmetic.
//! Decimal division and rounding take a scale and a rounding strategy;
//! neither uses binary floating point.
//!
//! No function panics on what a caller gives it: a text that is no number, a
//! zero divisor and a scale that is too large are errors. `parse` takes at most
//! `MAX_DIGITS` digits, since the time of a product grows with the digits of
//! both sides. What you multiply again and again has no limit but yours.

pub mod integer;
pub mod decimal;

pub use integer::{BigInt, MAX_DIGITS};
pub use decimal::{Decimal, Rounding, MAX_SCALE};

/// Errors in number parsing or arithmetic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidNumber,
    DivisionByZero,
    ScaleTooLarge,
    /// A text has more digits than the limit.
    TooLong,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Error::InvalidNumber => "not a number in plain decimal digits",
            Error::DivisionByZero => "division by zero",
            Error::ScaleTooLarge => "too many places after the point",
            Error::TooLong => "too many digits",
        })
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests;
