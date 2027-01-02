// Copyright Steven Allen and the authors of tempfile. From tempfile 3.27.0, src/util.rs, https://github.com/Stebalien/tempfile
// SPDX-License-Identifier: MIT OR Apache-2.0
// Modified by the Guizo project: the comments are gone, and the real crate makes the random part of a name.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::io;

use crate::error::IoResultExt;

pub fn create_helper<R>(
    base: &Path,
    prefix: &OsStr,
    suffix: &OsStr,
    random_len: usize,
    mut f: impl FnMut(PathBuf) -> io::Result<R>,
) -> io::Result<R> {
    let mut base = base; // re-borrow to shrink lifetime
    let base_path_storage; // slot to store the absolute path, if necessary.
    if !base.is_absolute() {
        let cur_dir = std::env::current_dir()?;
        base_path_storage = cur_dir.join(base);
        base = &base_path_storage;
    }

    let num_retries = if random_len != 0 {
        crate::NUM_RETRIES
    } else {
        1
    };
    for _ in 0..num_retries {
        let name = tempfile_rustc::name(Path::new(prefix), Path::new(suffix), random_len);
        let path = base.join(name);
        return match f(path) {
            Err(ref e) if e.kind() == io::ErrorKind::AlreadyExists && num_retries > 1 => continue,
            Err(ref e) if e.kind() == io::ErrorKind::AddrInUse && num_retries > 1 => continue,
            res => res,
        };
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "too many temporary files exist",
    ))
    .with_err_path(|| base)
}
