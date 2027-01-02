// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Tells when the files of a folder change, with `inotify` of Linux.
//!
//! A [`Watcher`] watches folders, one by one or with all that is under them ([`Watcher::add_tree`]), and
//! gives an [`Event`] for each file
//! that is made, written and closed, moved in or out, or deleted. It also says when a folder itself is
//! gone, and when Linux dropped events: [`Event::Lost`] means that the folders have to be read again.
//! It also says so when a new folder of a tree could not be watched.
//! The reader of the records of Linux, [`records`], does no IO.
//!
//! Where it stops: Linux only, and nothing about a file that is changed and left
//! open. Its names are those of `inotify(7)`. Tested, not proved.

mod record;
#[cfg(target_os = "linux")]
mod watcher;
#[cfg(all(test, target_os = "linux"))]
mod tests;

pub use crate::record::{CutShort, Record, records};
#[cfg(target_os = "linux")]
pub use crate::watcher::{Change, Event, Watcher};
