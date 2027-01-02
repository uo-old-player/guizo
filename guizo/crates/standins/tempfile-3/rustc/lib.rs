// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `tempfile` calls.

use std::path::{Path, PathBuf};

use tempfile::{Builder, TempPath};

/// A name with a random part. Nothing is made: the front makes the file or the folder, and asks again if it is there.
pub fn name(prefix: &Path, suffix: &Path, random: usize) -> PathBuf {
    let mut asked = Builder::new();
    asked.prefix(prefix).suffix(suffix).rand_bytes(random).disable_cleanup(true);
    let made = asked.make_in("/", |_| Ok(())).expect("the closure gives no error");
    made.path().strip_prefix("/").unwrap_or(made.path()).to_path_buf()
}

/// Renames, and gives an error if the new name is there. The error is its number from the system and its text.
pub fn rename_new(from: &Path, to: &Path) -> Result<(), (Option<i32>, String)> {
    let mut path = TempPath::try_from_path(from).map_err(|why| (why.raw_os_error(), why.to_string()))?;
    path.disable_cleanup(true);
    path.persist_noclobber(to).map_err(|why| (why.error.raw_os_error(), why.error.to_string()))
}
