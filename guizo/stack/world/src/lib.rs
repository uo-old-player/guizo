// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The idea is after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// its `std.sys.MemFs` and `std/sim/fs.blood`. No code of it is here.

//! The files, the clock, the environment and the output of a program, as a value that it is given.
//!
//! A function that takes a [`World`] works on the machine with [`System`], and in a test with [`Memory`], which
//! touches nothing outside of the test. `Memory` can fail at a call, cut a write in the middle, and lose what was
//! not synced when the power goes. [`every_failure`] repeats a test with each call failing in its turn, and
//! [`every_crash`] with the power going at each call.
//! [The page of this library](https://github.com/guizo-project/guizo/blob/main/guizo/stack/world/README.md) has an
//! example.
//!
//! Where it stops: whole files by their path, with no open files, links, permissions, locks or sockets. A path is a
//! text with `/` between the names. After a power cut either every name that was not synced is there or none is, and
//! the same goes for the bytes: a disk can also keep some and lose others. Tested on Linux, not proved.

mod failures;
mod memory;
mod system;
#[cfg(test)]
mod tests;
mod tree;

pub use crate::failures::{Broken, Report, every_crash, every_failure};
pub use crate::memory::{How, Left, Memory};
pub use crate::system::System;

use std::io;
use std::time::Duration;

/// What a path leads to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    File,
    Folder,
}

/// Files and folders, by their path.
pub trait Files {
    /// All bytes of a file.
    fn read(&self, path: &str) -> io::Result<Vec<u8>>;

    /// Makes a file with these bytes, or puts them in the place of those that it has. It is not one step: a failure or
    /// a power cut can leave a part of them.
    fn write(&self, path: &str, bytes: &[u8]) -> io::Result<()>;

    /// Adds bytes to the end of a file, which is made if there is none.
    fn append(&self, path: &str, bytes: &[u8]) -> io::Result<()>;

    /// Waits until a power cut can't take what a file holds now, or for a folder, which names it holds now. A new file
    /// is safe when both it and its folder are synced.
    fn sync(&self, path: &str) -> io::Result<()>;

    /// Gives a file or folder another name, in one step. A file that has that name goes away.
    fn rename(&self, from: &str, to: &str) -> io::Result<()>;

    /// Removes a file.
    fn remove(&self, path: &str) -> io::Result<()>;

    /// Makes a folder in one that is there.
    fn make_folder(&self, path: &str) -> io::Result<()>;

    /// Removes a folder that has nothing in it.
    fn remove_folder(&self, path: &str) -> io::Result<()>;

    /// The names in a folder, in the order of their bytes.
    fn list(&self, path: &str) -> io::Result<Vec<String>>;

    /// What a path leads to, or `None` if there is nothing.
    fn kind(&self, path: &str) -> io::Result<Option<Kind>>;
}

/// The time.
pub trait Clock {
    /// The time since the first moment of 1970. It can jump when somebody sets the clock.
    fn now(&self) -> Duration;

    /// The time since some moment before. It never goes back.
    fn ticks(&self) -> Duration;

    /// Waits.
    fn sleep(&self, time: Duration);
}

/// What a program is started with.
pub trait Environment {
    /// A variable, if it is there and is text.
    fn variable(&self, name: &str) -> Option<String>;

    /// The arguments without the name of the program. One that is not text comes with marks in place of what is not.
    fn arguments(&self) -> Vec<String>;
}

/// What a program says.
pub trait Output {
    /// Writes to the standard output.
    fn say(&self, text: &str) -> io::Result<()>;

    /// Writes to the standard error.
    fn complain(&self, text: &str) -> io::Result<()>;
}

/// All of it. A function that needs less can ask for less.
pub trait World: Files + Clock + Environment + Output {}

impl<T: Files + Clock + Environment + Output> World for T {}
