// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A world in memory, which does what a test asks.

use crate::tree::Tree;
use crate::{Clock, Environment, Files, Kind, Output};
use std::collections::BTreeMap;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// Files, a clock, an environment and an output that no one else sees.
///
/// The calls of [`Files`] and [`Output`] are counted from 1, and one of them can be made to fail. The other functions
/// of `Memory` are for the test: they are not counted and never fail that way. A path without a `/` at its start begins
/// at the root too.
pub struct Memory {
    inside: Mutex<Inside>,
}

struct Inside {
    tree: Tree,
    variables: BTreeMap<String, String>,
    arguments: Vec<String>,
    /// The time of the clock when the test began, and what has passed since.
    began: Duration,
    passed: Duration,
    said: String,
    complained: String,
    calls: Vec<Called>,
    fault: Option<Fault>,
    is_off: bool,
}

#[derive(Clone)]
pub(crate) struct Called {
    pub(crate) what: String,
    /// Whether it writes bytes to a file, so that it can stop in the middle.
    pub(crate) writes: bool,
    failed: bool,
}

#[derive(Clone, Copy)]
struct Fault {
    /// The number of the call.
    at: usize,
    how: How,
    /// Whether the power goes, or only this call fails.
    power: bool,
}

/// What a write does if it stops in the middle.
type Half<'a> = dyn Fn(&mut Inside) -> io::Result<()> + 'a;

/// What a call did when it failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// Nothing.
    Nothing,
    /// A write wrote the first half of its bytes. Any other call did nothing.
    Half,
}

/// What is left of that which was not synced, when the power comes back. What was synced is always there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Left {
    /// Nothing.
    Synced,
    /// All.
    All,
    /// The names in the folders, but not the bytes in the files: a new file is there and empty.
    Names,
    /// The bytes in the files, but not the names in the folders: a new name is not there.
    Bytes,
    /// Half of the new bytes, and no names.
    HalfOfTheBytes,
    /// The names, and half of the new bytes.
    NamesAndHalfOfTheBytes,
}

impl Left {
    pub(crate) const EACH: [Left; 6] =
        [Left::Synced, Left::All, Left::Names, Left::Bytes, Left::HalfOfTheBytes, Left::NamesAndHalfOfTheBytes];
}

impl Default for Memory {
    fn default() -> Memory {
        Memory::new()
    }
}

impl Memory {
    /// A root folder with nothing in it, no variables and no arguments. The clock is at the start of 2026.
    pub fn new() -> Memory {
        Memory {
            inside: Mutex::new(Inside {
                tree: Tree::new(),
                variables: BTreeMap::new(),
                arguments: Vec::new(),
                began: Duration::from_secs(1_767_225_600),
                passed: Duration::ZERO,
                said: String::new(),
                complained: String::new(),
                calls: Vec::new(),
                fault: None,
                is_off: false,
            }),
        }
    }

    fn inside(&self) -> MutexGuard<'_, Inside> {
        self.inside.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// This world with a file, in folders that are made where they are missing. All of it is synced.
    ///
    /// # Panics
    /// If a file is where a folder has to be, or a folder is at `path`.
    pub fn with_file(self, path: &str, bytes: impl AsRef<[u8]>) -> Memory {
        {
            let mut inside = self.inside();
            for (at, _) in path.match_indices('/').filter(|(at, _)| *at > 0) {
                if inside.tree.kind(&path[..at]) != Some(Kind::Folder) {
                    inside.tree.make_folder(&path[..at]).expect("a file is where a folder has to be");
                }
            }
            *inside.tree.open(path).expect("there is no room for a file at this path") = bytes.as_ref().to_vec();
            inside.tree.sync_all();
        }
        self
    }

    /// This world with a variable in the environment.
    pub fn with_variable(self, name: &str, value: &str) -> Memory {
        self.inside().variables.insert(name.to_string(), value.to_string());
        self
    }

    /// This world with these arguments.
    pub fn with_arguments(self, arguments: &[&str]) -> Memory {
        self.inside().arguments = arguments.iter().map(|it| it.to_string()).collect();
        self
    }

    /// This world with the clock at a time since the first moment of 1970.
    pub fn with_time(self, now: Duration) -> Memory {
        self.inside().began = now;
        self
    }

    /// The bytes of a file, or `None` if there is no file.
    pub fn bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.inside().tree.read(path).ok()
    }

    /// The text of a file, or `None` if there is no file. What is not UTF-8 comes with marks in its place.
    pub fn text(&self, path: &str) -> Option<String> {
        self.bytes(path).map(|it| String::from_utf8_lossy(&it).into_owned())
    }

    /// The paths of all files, without a `/` at the start.
    pub fn files(&self) -> Vec<String> {
        self.inside().tree.files()
    }

    /// What was written to the standard output.
    pub fn said(&self) -> String {
        self.inside().said.clone()
    }

    /// What was written to the standard error.
    pub fn complained(&self) -> String {
        self.inside().complained.clone()
    }

    /// The calls in their order, with their paths. One that failed says so.
    pub fn calls(&self) -> Vec<String> {
        let inside = self.inside();
        inside.calls.iter().map(|it| if it.failed { format!("{}: failed", it.what) } else { it.what.clone() }).collect()
    }

    pub(crate) fn call(&self, number: usize) -> Option<Called> {
        self.inside().calls.get(number.wrapping_sub(1)).cloned()
    }

    /// Makes the call with this number fail, counted from the first that this world got. Those after it work.
    pub fn fail_at(&self, number: usize, how: How) {
        self.inside().fault = Some(Fault { at: number, how, power: false });
    }

    /// Makes the power go at the call with this number. That one and all after it fail, until [`Memory::restart`].
    pub fn power_off_at(&self, number: usize, how: How) {
        self.inside().fault = Some(Fault { at: number, how, power: true });
    }

    /// The power went, if it was not off yet, and is back. The files are what `left` says.
    pub fn restart(&self, left: Left) {
        let mut inside = self.inside();
        inside.tree.lose(left);
        inside.is_off = false;
        inside.fault = None;
    }

    /// Notes a call, and does it unless it has to fail. `half` is what it does if it stops in the middle.
    fn take<T>(
        &self,
        what: String,
        half: Option<&Half<'_>>,
        whole: impl FnOnce(&mut Inside) -> io::Result<T>,
    ) -> io::Result<T> {
        let mut inside = self.inside();
        let number = inside.calls.len() + 1;
        inside.calls.push(Called { what, writes: half.is_some(), failed: false });
        let result = if inside.is_off {
            Err(io::Error::other("the power is off"))
        } else {
            match inside.fault {
                Some(fault) if fault.at == number => {
                    inside.is_off = fault.power;
                    let done = match half {
                        Some(half) if fault.how == How::Half => half(&mut inside),
                        _ => Ok(()),
                    };
                    done.and_then(|()| {
                        let text = if fault.power { "the power went" } else { "this call was made to fail" };
                        Err(io::Error::other(text))
                    })
                }
                _ => whole(&mut inside),
            }
        };
        inside.calls[number - 1].failed = result.is_err();
        result
    }
}

fn write(inside: &mut Inside, path: &str, bytes: &[u8]) -> io::Result<()> {
    let file = inside.tree.open(path)?;
    file.clear();
    file.extend_from_slice(bytes);
    Ok(())
}

fn append(inside: &mut Inside, path: &str, bytes: &[u8]) -> io::Result<()> {
    inside.tree.open(path)?.extend_from_slice(bytes);
    Ok(())
}

impl Files for Memory {
    fn read(&self, path: &str) -> io::Result<Vec<u8>> {
        self.take(format!("read {path}"), None, |inside| inside.tree.read(path))
    }

    fn write(&self, path: &str, bytes: &[u8]) -> io::Result<()> {
        let what = format!("write {path}, {} bytes", bytes.len());
        let half = |inside: &mut Inside| write(inside, path, &bytes[..bytes.len() / 2]);
        self.take(what, Some(&half), |inside| write(inside, path, bytes))
    }

    fn append(&self, path: &str, bytes: &[u8]) -> io::Result<()> {
        let what = format!("append {path}, {} bytes", bytes.len());
        let half = |inside: &mut Inside| append(inside, path, &bytes[..bytes.len() / 2]);
        self.take(what, Some(&half), |inside| append(inside, path, bytes))
    }

    fn sync(&self, path: &str) -> io::Result<()> {
        self.take(format!("sync {path}"), None, |inside| inside.tree.sync(path))
    }

    fn rename(&self, from: &str, to: &str) -> io::Result<()> {
        self.take(format!("rename {from} to {to}"), None, |inside| inside.tree.rename(from, to))
    }

    fn remove(&self, path: &str) -> io::Result<()> {
        self.take(format!("remove {path}"), None, |inside| inside.tree.remove(path))
    }

    fn make_folder(&self, path: &str) -> io::Result<()> {
        self.take(format!("make folder {path}"), None, |inside| inside.tree.make_folder(path))
    }

    fn remove_folder(&self, path: &str) -> io::Result<()> {
        self.take(format!("remove folder {path}"), None, |inside| inside.tree.remove_folder(path))
    }

    fn list(&self, path: &str) -> io::Result<Vec<String>> {
        self.take(format!("list {path}"), None, |inside| inside.tree.list(path))
    }

    fn kind(&self, path: &str) -> io::Result<Option<Kind>> {
        self.take(format!("kind {path}"), None, |inside| Ok(inside.tree.kind(path)))
    }
}

impl Clock for Memory {
    fn now(&self) -> Duration {
        let inside = self.inside();
        inside.began + inside.passed
    }

    fn ticks(&self) -> Duration {
        self.inside().passed
    }

    /// Comes back at once, and the clock has gone on.
    fn sleep(&self, time: Duration) {
        self.inside().passed += time;
    }
}

impl Environment for Memory {
    fn variable(&self, name: &str) -> Option<String> {
        self.inside().variables.get(name).cloned()
    }

    fn arguments(&self) -> Vec<String> {
        self.inside().arguments.clone()
    }
}

impl Output for Memory {
    fn say(&self, text: &str) -> io::Result<()> {
        self.take(format!("say {text:?}"), None, |inside| {
            inside.said.push_str(text);
            Ok(())
        })
    }

    fn complain(&self, text: &str) -> io::Result<()> {
        self.take(format!("complain {text:?}"), None, |inside| {
            inside.complained.push_str(text);
            Ok(())
        })
    }
}
