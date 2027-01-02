// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `self-replace` 1. `rustc` builds the real crate, and this calls it.

use std::io;
use std::path::Path;

fn or_error(done: Result<(), (Option<i32>, String)>) -> io::Result<()> {
    done.map_err(|(code, text)| match code {
        Some(code) => io::Error::from_raw_os_error(code),
        None => io::Error::other(text),
    })
}

pub fn self_replace<P: AsRef<Path>>(new_executable: P) -> io::Result<()> {
    or_error(self_replace_rustc::replace(new_executable.as_ref()))
}

pub fn self_delete() -> io::Result<()> {
    or_error(self_replace_rustc::delete())
}

pub fn self_delete_at<P: AsRef<Path>>(exe: P) -> io::Result<()> {
    or_error(self_replace_rustc::delete_at(exe.as_ref()))
}

pub fn self_delete_outside_path<P: AsRef<Path>>(path: P) -> io::Result<()> {
    or_error(self_replace_rustc::delete_outside(path.as_ref()))
}
