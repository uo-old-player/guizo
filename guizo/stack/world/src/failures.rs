// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A test again and again, with something else going wrong each time.

use crate::{How, Left, Memory};
use std::fmt::{self, Debug, Display, Formatter};

/// The most calls that are made to fail. A test that makes more gets [`Report::stopped`].
const MOST: usize = 2_000;

/// What came of all the runs.
pub struct Report {
    /// How many runs there were.
    pub runs: usize,
    /// The runs that went wrong.
    pub broken: Vec<Broken>,
    /// Whether it ended before each call had its turn, because there are more than two thousand.
    pub stopped: bool,
}

/// A run that went wrong.
pub struct Broken {
    /// The number of the call that failed, from 1, or `None` if none did.
    pub call: Option<usize>,
    /// What it did before it failed.
    pub how: How,
    /// What the power cut left, if there was one.
    pub left: Option<Left>,
    /// What the test said.
    pub why: String,
    /// The calls of the run.
    pub calls: Vec<String>,
}

/// Runs a test once with nothing failing, and then once for each call that it makes, with that call failing. A write
/// fails in two ways: with nothing done, and in the middle.
///
/// `begin` makes the world of each run. `test` does the work and says what is wrong after it, if something is. A call
/// that failed is an error that the code under test has to live with, and not one of the test.
pub fn every_failure(begin: impl Fn() -> Memory, test: impl Fn(&Memory) -> Result<(), String>) -> Report {
    let mut report = Report { runs: 0, broken: Vec::new(), stopped: false };
    let mut run = |fault: Option<(usize, How)>| {
        let world = begin();
        // What `begin` called is not a part of the test.
        let before = world.calls().len();
        if let Some((call, how)) = fault {
            world.fail_at(before + call, how);
        }
        let result = test(&world);
        report.runs += 1;
        let reached = fault.and_then(|(call, _)| world.call(before + call));
        // A run that never came to the call is the one without a fault again.
        if let Err(why) = result
            && (fault.is_none() || reached.is_some())
        {
            let (call, how) = fault.map_or((None, How::Nothing), |(call, how)| (Some(call), how));
            report.broken.push(Broken { call, how, left: None, why, calls: world.calls().split_off(before) });
        }
        reached
    };
    run(None);
    for call in 1.. {
        if call > MOST {
            report.stopped = true;
            break;
        }
        match run(Some((call, How::Nothing))) {
            None => break,
            Some(called) if called.writes => drop(run(Some((call, How::Half)))),
            Some(_) => {}
        }
    }
    report
}

/// Runs `work` again and again, with the power going at each call, at the middle of each write, and after the end. Then
/// the power is back, and `look` says what is wrong, if something is.
///
/// Each cut is tried with all that [`Left`] can be. `begin` makes the world of each run. `look` can call the code that
/// starts the program again, since no call fails any more.
pub fn every_crash(
    begin: impl Fn() -> Memory,
    work: impl Fn(&Memory),
    look: impl Fn(&Memory) -> Result<(), String>,
) -> Report {
    let mut report = Report { runs: 0, broken: Vec::new(), stopped: false };
    let mut run = |call: usize, how: How| {
        let mut reached = None;
        for left in Left::EACH {
            let world = begin();
            let before = world.calls().len();
            world.power_off_at(before + call, how);
            work(&world);
            reached = world.call(before + call);
            let calls = world.calls().split_off(before);
            world.restart(left);
            report.runs += 1;
            if let Err(why) = look(&world) {
                let call = reached.is_some().then_some(call);
                report.broken.push(Broken { call, how, left: Some(left), why, calls });
            }
        }
        reached
    };
    for call in 1.. {
        if call > MOST {
            report.stopped = true;
            break;
        }
        match run(call, How::Nothing) {
            None => break,
            Some(called) if called.writes => drop(run(call, How::Half)),
            Some(_) => {}
        }
    }
    report
}

impl Report {
    /// Whether every run went well, and each call had its turn.
    pub fn passed(&self) -> bool {
        self.broken.is_empty() && !self.stopped
    }

    /// For a test: ends it with the first run that went wrong.
    ///
    /// # Panics
    /// If a run went wrong, or not every call had its turn.
    pub fn assert_passed(&self) {
        assert!(self.passed(), "{self}");
    }
}

impl Display for Report {
    /// The counts, and the first run that went wrong.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} runs, {} went wrong", self.runs, self.broken.len())?;
        if self.stopped {
            write!(f, ". There are more calls than were tried")?;
        }
        if let Some(broken) = self.broken.first() {
            write!(f, "\n{broken}")?;
        }
        Ok(())
    }
}

impl Display for Broken {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let middle = if self.how == How::Half { ", in the middle" } else { "" };
        match (self.call, self.left) {
            (Some(call), None) => write!(f, "with call {call} failing{middle}")?,
            (None, None) => write!(f, "with no call failing")?,
            (Some(call), Some(left)) => write!(f, "with the power going at call {call}{middle}, and {left:?} left")?,
            (None, Some(left)) => write!(f, "with the power going after the end, and {left:?} left")?,
        }
        write!(f, ": {}", self.why)?;
        for (at, call) in self.calls.iter().enumerate() {
            write!(f, "\n  {}. {call}", at + 1)?;
        }
        Ok(())
    }
}

impl Debug for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

impl Debug for Broken {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}
