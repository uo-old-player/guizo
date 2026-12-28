// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The watcher: its descriptor, its folders, and what a record means.

use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Read};
#[allow(unused_imports)] // Rustc needs it for `from_vec`, which the library of Guizo has on the type.
use std::os::unix::ffi::OsStringExt;
use std::os::fd::{AsRawFd, FromRawFd, RawFd};
use std::path::{Path, PathBuf};

use crate::record::{Record, records};

// The bits of `inotify(7)`, the same on each machine that Linux runs on.
const IN_CLOSE_WRITE: u32 = 0x8;
const IN_MOVED_FROM: u32 = 0x40;
const IN_MOVED_TO: u32 = 0x80;
const IN_CREATE: u32 = 0x100;
const IN_DELETE: u32 = 0x200;
const IN_DELETE_SELF: u32 = 0x400;
const IN_MOVE_SELF: u32 = 0x800;
const IN_UNMOUNT: u32 = 0x2000;
pub(crate) const IN_Q_OVERFLOW: u32 = 0x4000;
const IN_IGNORED: u32 = 0x8000;
const IN_ONLYDIR: u32 = 0x0100_0000;
const IN_ISDIR: u32 = 0x4000_0000;

// The flags of `inotify_init1`: those of `O_NONBLOCK` and `O_CLOEXEC`.
const IN_NONBLOCK: u32 = 0x800;
const IN_CLOEXEC: u32 = 0x8_0000;

const WATCHED: u32 = IN_CLOSE_WRITE
    | IN_MOVED_FROM
    | IN_MOVED_TO
    | IN_CREATE
    | IN_DELETE
    | IN_DELETE_SELF
    | IN_MOVE_SELF
    | IN_ONLYDIR;

/// What happened to a name in a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// A file or a folder was made. A file may still be written to.
    Made,
    /// A file that was open for writing was closed.
    Written,
    /// It came by a rename, from this folder or another. It may have taken the place of a file.
    MovedIn,
    /// It left by a rename, to this folder or another.
    MovedOut,
    /// It was deleted.
    Deleted,
}

/// What a [`Watcher`] tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Something happened to a name in a watched folder.
    Changed {
        folder: PathBuf,
        name: OsString,
        change: Change,
        /// Whether the name is that of a folder.
        is_folder: bool,
        /// The number that `MovedOut` and `MovedIn` of one rename share, and 0 for the rest.
        cookie: u32,
    },
    /// A watched folder was deleted, moved or unmounted. It is not watched any more.
    Gone { folder: PathBuf },
    /// Linux dropped events, because nobody read them in time. Read the folders again.
    Lost,
}

// Puts in `events` what the records mean. A folder that is gone leaves `folders`, and `moved` gets the
// number of each watch that Linux still has.
pub(crate) fn translate(
    records: &[Record<'_>],
    folders: &mut Vec<(i32, PathBuf)>,
    events: &mut Vec<Event>,
    moved: &mut Vec<i32>,
) {
    for record in records {
        let mask = record.mask;
        if mask & IN_Q_OVERFLOW != 0 {
            events.push(Event::Lost);
            continue;
        }
        let mut index = 0;
        while index < folders.len() && folders[index].0 != record.watch {
            index += 1;
        }
        // A watch that the caller took away may still have records on the way.
        if index == folders.len() {
            continue;
        }
        if mask & (IN_DELETE_SELF | IN_MOVE_SELF | IN_UNMOUNT | IN_IGNORED) != 0 {
            let (watch, folder) = folders.remove(index);
            if mask & IN_MOVE_SELF != 0 {
                moved.push(watch);
            }
            events.push(Event::Gone { folder });
            continue;
        }
        let change = if mask & IN_CREATE != 0 {
            Change::Made
        } else if mask & IN_CLOSE_WRITE != 0 {
            Change::Written
        } else if mask & IN_MOVED_FROM != 0 {
            Change::MovedOut
        } else if mask & IN_MOVED_TO != 0 {
            Change::MovedIn
        } else if mask & IN_DELETE != 0 {
            Change::Deleted
        } else {
            continue;
        };
        events.push(Event::Changed {
            folder: folders[index].1.clone(),
            name: OsString::from_vec(record.name.to_vec()),
            change,
            is_folder: mask & IN_ISDIR != 0,
            cookie: record.cookie,
        });
    }
}

/// Watches folders.
pub struct Watcher {
    // The descriptor of `inotify`. A `File` reads it and closes it.
    file: File,
    folders: Vec<(i32, PathBuf)>,
}

impl Watcher {
    /// A watcher whose [`read`](Watcher::read) waits until there is something to read.
    pub fn new() -> io::Result<Watcher> {
        Watcher::with(IN_CLOEXEC)
    }

    /// A watcher whose [`read`](Watcher::read) never waits. Ask the system when the descriptor, from
    /// `as_raw_fd`, can be read.
    pub fn nonblocking() -> io::Result<Watcher> {
        Watcher::with(IN_CLOEXEC | IN_NONBLOCK)
    }

    fn with(flags: u32) -> io::Result<Watcher> {
        let descriptor = sys::init(flags)?;
        // SAFETY: the descriptor was just made, is open, and nothing else owns it.
        let file = unsafe { File::from_raw_fd(descriptor) };
        Ok(Watcher { file, folders: Vec::new() })
    }

    /// Watches the folder. The events name it by this path. A folder that is watched already, under
    /// this path or another, takes this one. A path that is not a folder is an error.
    pub fn add(&mut self, folder: &Path) -> io::Result<()> {
        let mut path = folder.as_os_str().as_encoded_bytes().to_vec();
        let mut at = 0;
        while at < path.len() {
            if path[at] == 0 {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, "a zero in a path"));
            }
            at += 1;
        }
        path.push(0);
        let watch = sys::add(self.file.as_raw_fd(), &path, WATCHED)?;
        let mut index = 0;
        while index < self.folders.len() && self.folders[index].0 != watch {
            index += 1;
        }
        if index < self.folders.len() {
            self.folders.remove(index);
        }
        self.folders.push((watch, folder.to_path_buf()));
        Ok(())
    }

    /// Stops watching the folder that was added under this path. It says nothing for one that is not
    /// watched.
    pub fn remove(&mut self, folder: &Path) -> io::Result<()> {
        let mut index = 0;
        while index < self.folders.len() && self.folders[index].1.as_os_str() != folder.as_os_str() {
            index += 1;
        }
        if index == self.folders.len() {
            return Ok(());
        }
        let (watch, _) = self.folders.remove(index);
        sys::remove(self.file.as_raw_fd(), watch)
    }

    /// The events of one read. The list is empty when a watcher that does not wait has nothing to
    /// read, and may be empty when what was read says nothing about a watched folder.
    pub fn read(&mut self) -> io::Result<Vec<Event>> {
        // Room for many records: the longest has 16 bytes and a name of 256.
        let mut buffer = vec![0u8; 4096];
        let mut events = Vec::new();
        let count = match self.file.read(&mut buffer) {
            Ok(count) => count,
            Err(error) => {
                let kind = error.kind();
                if kind == io::ErrorKind::WouldBlock || kind == io::ErrorKind::Interrupted {
                    return Ok(events);
                }
                return Err(error);
            }
        };
        let found = match records(&buffer[..count]) {
            Ok(found) => found,
            Err(_) => return Err(io::Error::new(io::ErrorKind::InvalidData, "a record cut short")),
        };
        let mut moved = Vec::new();
        translate(&found, &mut self.folders, &mut events, &mut moved);
        for &watch in &moved {
            // Linux keeps the watch of a folder that moved. It may be gone by now, which is as good.
            let _ = sys::remove(self.file.as_raw_fd(), watch);
        }
        Ok(events)
    }
}

impl AsRawFd for Watcher {
    fn as_raw_fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }
}

// Rattle links no C library, and is the one Linux build whose `target_env` is empty: its `std` has the
// three calls.
#[cfg(all(target_os = "linux", target_env = ""))]
mod sys {
    use std::io;

    fn answer(result: isize) -> io::Result<i32> {
        if result < 0 { Err(io::Error::from_raw_os_error(-result as i32)) } else { Ok(result as i32) }
    }

    pub(super) fn init(flags: u32) -> io::Result<i32> {
        answer(std::os::linux::inotify_init1(flags))
    }

    /// `path` ends with its only zero.
    pub(super) fn add(descriptor: i32, path: &[u8], mask: u32) -> io::Result<i32> {
        answer(std::os::linux::inotify_add_watch(descriptor as u32, path, mask))
    }

    pub(super) fn remove(descriptor: i32, watch: i32) -> io::Result<()> {
        answer(std::os::linux::inotify_rm_watch(descriptor as u32, watch as u32))?;
        Ok(())
    }
}

#[cfg(all(target_os = "linux", not(target_env = "")))]
mod sys {
    use std::io;

    unsafe extern "C" {
        fn inotify_init1(flags: i32) -> i32;
        fn inotify_add_watch(descriptor: i32, path: *const u8, mask: u32) -> i32;
        fn inotify_rm_watch(descriptor: i32, watch: i32) -> i32;
    }

    fn answer(result: i32) -> io::Result<i32> {
        if result < 0 { Err(io::Error::last_os_error()) } else { Ok(result) }
    }

    pub(super) fn init(flags: u32) -> io::Result<i32> {
        // SAFETY: the call takes a number and touches no memory of the program.
        answer(unsafe { inotify_init1(flags as i32) })
    }

    /// `path` ends with its only zero.
    pub(super) fn add(descriptor: i32, path: &[u8], mask: u32) -> io::Result<i32> {
        // SAFETY: `path` is a live slice that ends with a zero, which the call only reads.
        answer(unsafe { inotify_add_watch(descriptor, path.as_ptr(), mask) })
    }

    pub(super) fn remove(descriptor: i32, watch: i32) -> io::Result<()> {
        // SAFETY: the call takes numbers and touches no memory of the program.
        answer(unsafe { inotify_rm_watch(descriptor, watch) })?;
        Ok(())
    }
}
