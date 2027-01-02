// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `self-replace` calls. An error goes over as its number from the system, if it has one, and
//! as its text.

use std::io;
use std::path::Path;

fn told(why: io::Error) -> (Option<i32>, String) {
    (why.raw_os_error(), why.to_string())
}

pub fn replace(new_executable: &Path) -> Result<(), (Option<i32>, String)> {
    self_replace::self_replace(new_executable).map_err(told)
}

pub fn delete() -> Result<(), (Option<i32>, String)> {
    self_replace::self_delete().map_err(told)
}

pub fn delete_at(exe: &Path) -> Result<(), (Option<i32>, String)> {
    self_replace::self_delete_at(exe).map_err(told)
}

pub fn delete_outside(path: &Path) -> Result<(), (Option<i32>, String)> {
    self_replace::self_delete_outside_path(path).map_err(told)
}
