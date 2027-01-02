// Copyright Steven Allen and the authors of tempfile. From tempfile 3.27.0, src/dir/imp/unix.rs and src/file/imp/unix.rs, https://github.com/Stebalien/tempfile
// SPDX-License-Identifier: MIT OR Apache-2.0
// Modified by the Guizo project: both are one file, `std` does what `rustix` did, and the real crate renames without replacing.

use std::ffi::OsStr;
use std::fs::{self, DirBuilder, File, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::error::IoResultExt;
use crate::{util, TempDir};

const O_TMPFILE: i32 = 0o20200000;
const ENOENT: i32 = 2;
const EISDIR: i32 = 21;
const EOPNOTSUPP: i32 = 95;

pub fn create_dir(path: PathBuf, permissions: Option<&Permissions>, disable_cleanup: bool) -> io::Result<TempDir> {
    let mut dir_options = DirBuilder::new();
    if let Some(p) = permissions {
        dir_options.mode(p.mode());
    }
    dir_options.create(&path).with_err_path(|| &path).map(|_| TempDir {
        path: path.into_boxed_path(),
        disable_cleanup,
    })
}

pub fn create_named(path: &Path, open_options: &mut OpenOptions, permissions: Option<&Permissions>) -> io::Result<File> {
    open_options.read(true).write(true).create_new(true);
    open_options.mode(permissions.map(|p| p.mode()).unwrap_or(0o600));
    open_options.open(path)
}

pub fn create_file(dir: &Path) -> io::Result<File> {
    let unnamed = OpenOptions::new().read(true).write(true).custom_flags(O_TMPFILE).open(dir);
    match unnamed {
        Err(e) if matches!(e.raw_os_error(), Some(EOPNOTSUPP | EISDIR | ENOENT)) => create_unix(dir),
        done => done,
    }
}

fn create_unix(dir: &Path) -> io::Result<File> {
    util::create_helper(dir, OsStr::new(".tmp"), OsStr::new(""), crate::NUM_RAND_CHARS, |path| {
        let file = create_named(&path, &mut OpenOptions::new(), None)?;
        let _ = fs::remove_file(&path);
        Ok(file)
    })
}

pub fn reopen(file: &File, path: &Path) -> io::Result<File> {
    let new_file = OpenOptions::new().read(true).write(true).open(path)?;
    let (old_meta, new_meta) = (file.metadata()?, new_file.metadata()?);
    if old_meta.dev() != new_meta.dev() || old_meta.ino() != new_meta.ino() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "original tempfile has been replaced"));
    }
    Ok(new_file)
}

pub fn persist(old_path: &Path, new_path: &Path, overwrite: bool) -> io::Result<()> {
    if overwrite {
        return fs::rename(old_path, new_path);
    }
    match tempfile_rustc::rename_new(old_path, new_path) {
        Ok(()) => Ok(()),
        Err((Some(code), _)) => Err(io::Error::from_raw_os_error(code)),
        Err((None, text)) => Err(io::Error::other(text)),
    }
}

pub fn keep(_: &Path) -> io::Result<()> {
    Ok(())
}
