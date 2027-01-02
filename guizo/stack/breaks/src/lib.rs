// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The idea is after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// its `verify.breaks`. No code of it is here.

//! Tests a test: runs checks on versions of a piece of code that each have a fault, and names what they let pass.
//!
//! A check that never failed says little. [`Versions`] holds the right piece and those with a fault, and
//! [`Versions::try_checks`] runs every check on each. [The page of this library][page] has an example.
//!
//! - A fault that no check finds is in [`Report::missed`], with its name.
//! - The right piece has to pass every check, since a check that refuses all finds every fault: [`Report::refused`].
//! - A fault can come with the words that its check has to say. If another check finds it by chance, and none says
//!   them, it is in [`Report::elsewhere`].
//! - A check that finds no fault is in [`Report::idle`]. Either it is of no use, or a fault is not in the list yet.
//!
//! A piece is a value of any type: a function, a `struct` with a field that names the fault, or what a test needs to
//! make one.
//!
//! Where it stops: you write the faults, and nothing makes them for you. A check gives back what is wrong. One that
//! panics ends the program with Guizo, and one that never comes back on some fault keeps it waiting. Tested, not
//! proved.
//!
//! [page]: https://github.com/guizo-project/guizo/blob/main/guizo/stack/breaks/README.md

#[cfg(test)]
mod tests;

use std::fmt::{self, Debug, Display, Formatter};

/// A check: its name, and what says what is wrong with a piece, if something is.
pub type Check<'a, T> = (&'a str, &'a dyn Fn(&T) -> Result<(), String>);

/// A piece of code that is right, and versions of it with a fault.
pub struct Versions<T> {
    right: T,
    faults: Vec<Fault<T>>,
}

struct Fault<T> {
    name: String,
    /// What the check that is there for it says.
    says: Option<String>,
    piece: T,
}

/// What the checks found.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// How many versions with a fault there are.
    pub faults: usize,
    /// The faults that a check found, each with the first check that did.
    pub found: Vec<Found>,
    /// The names of the faults that no check found.
    pub missed: Vec<String>,
    /// The faults that were found by checks that did not say the words asked for, each with the first of them.
    pub elsewhere: Vec<Found>,
    /// The checks that refused the right piece, and what they said. The fault is empty.
    pub refused: Vec<Found>,
    /// The names of the checks that found no fault.
    pub idle: Vec<String>,
}

/// A check that said that something is wrong.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Found {
    /// The name of the fault.
    pub fault: String,
    /// The name of the check.
    pub check: String,
    /// What it said.
    pub said: String,
}

impl<T> Versions<T> {
    /// The piece that is right, with no faults yet.
    pub fn of(right: T) -> Versions<T> {
        Versions { right, faults: Vec::new() }
    }

    /// These versions, and one with a fault.
    pub fn with(mut self, name: &str, piece: T) -> Versions<T> {
        self.faults.push(Fault { name: name.to_string(), says: None, piece });
        self
    }

    /// These versions, and one with a fault for which a check has to say something with the words `says` in it.
    pub fn with_words(mut self, name: &str, says: &str, piece: T) -> Versions<T> {
        self.faults.push(Fault { name: name.to_string(), says: Some(says.to_string()), piece });
        self
    }

    /// Runs one check on every version.
    pub fn try_check(&self, check: impl Fn(&T) -> Result<(), String>) -> Report {
        self.try_checks(&[("the check", &check)])
    }

    /// Runs each check on every version.
    pub fn try_checks(&self, checks: &[Check<'_, T>]) -> Report {
        let mut report = Report { faults: self.faults.len(), ..Report::default() };
        let mut useful = vec![false; checks.len()];
        for (name, check) in checks {
            if let Err(said) = check(&self.right) {
                report.refused.push(Found { fault: String::new(), check: name.to_string(), said });
            }
        }
        for fault in &self.faults {
            let mut found: Option<Found> = None;
            let mut has_words = false;
            for ((name, check), useful) in checks.iter().zip(&mut useful) {
                let Err(said) = check(&fault.piece) else { continue };
                *useful = true;
                let fits = fault.says.as_ref().is_none_or(|it| said.contains(it.as_str()));
                // The first one that says the words, or else the first one.
                if found.is_none() || (fits && !has_words) {
                    found = Some(Found { fault: fault.name.clone(), check: name.to_string(), said });
                }
                has_words |= fits;
            }
            match found {
                None => report.missed.push(fault.name.clone()),
                Some(found) if has_words => report.found.push(found),
                Some(found) => report.elsewhere.push(found),
            }
        }
        report.idle = checks.iter().zip(&useful).filter(|it| !it.1).map(|it| it.0.0.to_string()).collect();
        report
    }
}

impl Report {
    /// Whether the checks take the right piece and find each fault, in the words that were asked for. With no faults
    /// they showed nothing, and this says no. Idle checks don't count against it.
    pub fn all_found(&self) -> bool {
        self.faults > 0 && self.missed.is_empty() && self.elsewhere.is_empty() && self.refused.is_empty()
    }

    /// For a test: ends it with the report, unless [`Report::all_found`].
    ///
    /// # Panics
    /// If a fault got through, or the right piece did not.
    pub fn assert_all_found(&self) {
        assert!(self.all_found(), "{self}");
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} of {} faults found", self.found.len(), self.faults)?;
        for Found { check, said, .. } in &self.refused {
            write!(f, "\n  {check} refuses the right version: {said}")?;
        }
        for name in &self.missed {
            write!(f, "\n  no check finds: {name}")?;
        }
        for Found { fault, check, said } in &self.elsewhere {
            write!(f, "\n  found for another reason: {fault}. {check} says: {said}")?;
        }
        for name in &self.idle {
            write!(f, "\n  {name} finds no fault of these")?;
        }
        Ok(())
    }
}

impl Debug for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}
