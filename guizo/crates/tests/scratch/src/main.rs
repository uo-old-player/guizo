// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `tempfile` as a program uses it: folders and files that go away, and those that stay.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tempfile::{Builder, NamedTempFile, TempDir, tempdir, tempdir_in, tempfile_in};

fn mode(path: &Path) -> io::Result<String> {
    Ok(format!("{:o}", fs::metadata(path)?.permissions().mode() & 0o777))
}

fn count(folder: &Path) -> io::Result<usize> {
    Ok(fs::read_dir(folder)?.count())
}

fn main() -> io::Result<()> {
    let outer = tempdir()?;
    let root = outer.path().to_path_buf();
    println!("{} {}", root.is_dir(), mode(&root)?);

    // A folder goes with all that is in it.
    let inner = tempdir_in(&root)?;
    let name = inner.path().file_name().unwrap().to_str().unwrap().to_string();
    println!("{} {}", name.starts_with(".tmp"), name.len());
    fs::write(inner.path().join("a"), "one")?;
    println!("{}", count(&root)?);
    drop(inner);
    println!("{}", count(&root)?);
    let closed = TempDir::with_prefix_in("work-", &root)?;
    println!("{}", closed.path().file_name().unwrap().to_str().unwrap().starts_with("work-"));
    fs::remove_dir(closed.path())?;
    let refused = closed.close().unwrap_err();
    println!("{:?} {}", refused.kind(), refused.to_string().contains("os error 2"));
    let kept = tempdir_in(&root)?.keep();
    println!("{}", kept.is_dir());

    // The name that was asked for, and a second one of the same name.
    let named = Builder::new().prefix("log-").suffix(".txt").rand_bytes(0).tempfile_in(&root)?;
    println!("{:?} {}", named.path().file_name(), mode(named.path())?);
    let twice = Builder::new().prefix("log-").suffix(".txt").rand_bytes(0).tempfile_in(&root).unwrap_err();
    println!("{:?} {}", twice.kind(), twice.to_string().contains("log-.txt"));
    let long = Builder::new().prefix("x").rand_bytes(12).tempdir_in(&root)?;
    println!("{}", long.path().file_name().unwrap().len());

    // A file with a name: written, read again, and moved.
    let mut file = NamedTempFile::new_in(&root)?;
    write!(file, "{} and {}", 1, 2)?;
    let mut text = String::new();
    file.reopen()?.read_to_string(&mut text)?;
    file.seek(SeekFrom::Start(6))?;
    let mut rest = String::new();
    file.read_to_string(&mut rest)?;
    println!("{text:?} {rest:?}");
    let new = root.join("new");
    let mut same = file.persist(&new)?;
    same.write_all(b"!")?;
    println!("{:?}", fs::read_to_string(&new)?);
    let other = NamedTempFile::new_in(&root)?;
    let refused = other.persist_noclobber(&new).unwrap_err();
    println!("{:?} {:?}", refused.error.kind(), refused.error.raw_os_error());
    let (_, stays) = refused.file.keep()?;
    println!("{}", stays.exists());
    let path = NamedTempFile::new_in(&root)?.into_temp_path();
    let place = path.to_path_buf();
    println!("{}", place.exists());
    path.close()?;
    println!("{}", place.exists());

    // A file with no name.
    let before = count(&root)?;
    let mut nameless = tempfile_in(&root)?;
    nameless.write_all(b"nobody sees it")?;
    nameless.rewind()?;
    let mut text = String::new();
    nameless.read_to_string(&mut text)?;
    println!("{text:?} {}", count(&root)? == before);

    let missing = tempdir_in(root.join("not/there")).unwrap_err();
    println!("{:?}", missing.kind());
    outer.close()?;
    println!("{}", root.exists());
    Ok(())
}
