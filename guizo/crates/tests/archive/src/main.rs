// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `tar` and `filetime`: write an archive, read it back, unpack it, and what goes wrong.

use std::fs::{self, File};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use filetime::FileTime;
use tar::{Archive, Builder, EntryType, Header};

fn header(size: u64, mode: u32) -> Header {
    let mut header = Header::new_gnu();
    header.set_size(size);
    header.set_mode(mode);
    header.set_mtime(1_700_000_000);
    header.set_uid(1);
    header.set_gid(2);
    header.set_cksum();
    header
}

fn build(from: &Path) -> io::Result<Vec<u8>> {
    let mut builder = Builder::new(Vec::new());
    builder.follow_symlinks(false);
    builder.append_data(&mut header(6, 0o644), "a/hello.txt", &b"hello\n"[..])?;
    let long = format!("deep/{}/end.bin", "x".repeat(150));
    builder.append_data(&mut header(3, 0o755), &long, Cursor::new([1u8, 2, 3]))?;

    let mut link = header(0, 0o777);
    link.set_entry_type(EntryType::Symlink);
    builder.append_link(&mut link, "a/link", "hello.txt")?;

    let mut folder = header(0, 0o755);
    folder.set_entry_type(EntryType::Directory);
    builder.append_data(&mut folder, "a/sub/", io::empty())?;

    let mut old = Header::new_ustar();
    old.set_path("old.txt")?;
    old.set_size(2);
    old.set_mode(0o600);
    old.set_mtime(86_400);
    old.set_uid(3);
    old.set_gid(4);
    old.set_username("someone")?;
    old.set_groupname("people")?;
    old.set_entry_type(EntryType::Regular);
    old.set_cksum();
    builder.append(&old, &b"ok"[..])?;

    builder.append_path_with_name(from.join("on-disk"), "from/disk")?;
    builder.append_file("from/file", &mut File::open(from.join("on-disk"))?)?;
    builder.finish()?;
    builder.into_inner()
}

fn list(data: &[u8]) -> io::Result<()> {
    let mut archive = Archive::new(data);
    for entry in archive.entries()? {
        let mut entry = entry?;
        let path: PathBuf = entry.path()?.into_owned();
        let link = entry.link_name()?.map(|name| name.into_owned());
        let kind = entry.header().entry_type();
        let (size, mode) = (entry.size(), entry.header().mode()?);
        let mut text = Vec::new();
        entry.read_to_end(&mut text)?;
        println!(
            "{} {kind:?} {size} {mode:o} {link:?} {} {} {}",
            path.display(),
            kind.is_file(),
            kind.is_dir(),
            text.len()
        );
        if !path.starts_with("from") {
            let header = entry.header();
            println!("  {} {} {} {}", header.mtime()?, header.uid()?, header.gid()?, header.path_bytes().is_ascii());
        }
    }
    Ok(())
}

fn said<T>(what: &str, result: io::Result<T>) {
    match result {
        Ok(_) => println!("{what}: ok"),
        Err(why) => println!("{what}: {:?} {why}", why.kind()),
    }
}

fn first(data: &[u8]) -> io::Result<()> {
    for entry in Archive::new(data).entries()? {
        io::copy(&mut entry?, &mut io::sink())?;
    }
    Ok(())
}

/// The paths that read with `seek`, skip the holes of a file and ask the system for an owner.
fn more(root: &Path, data: &[u8]) -> io::Result<()> {
    for entry in Archive::new(Cursor::new(data)).entries_with_seek()? {
        let mut entry = entry?;
        let mut text = Vec::new();
        entry.read_to_end(&mut text)?;
        println!("seek {} {}", entry.path()?.display(), text.len());
    }

    let holes = root.join("holes");
    let mut file = File::create(&holes)?;
    file.write_all(b"begin")?;
    file.seek(SeekFrom::Start(1 << 20))?;
    file.write_all(b"end")?;
    drop(file);
    let mut builder = Builder::new(Vec::new());
    builder.append_path_with_name(&holes, "holes")?;
    let packed = builder.into_inner()?;
    println!("holes {} {:?}", packed.len(), Header::from_byte_slice(&packed[..512]).entry_type());
    for entry in Archive::new(Cursor::new(&packed[..])).entries_with_seek()? {
        let mut entry = entry?;
        let mut text = Vec::new();
        entry.read_to_end(&mut text)?;
        println!("holes {} {}", text.len(), text.iter().filter(|byte| **byte != 0).count());
    }

    let mut archive = Archive::new(data);
    archive.set_preserve_ownerships(true);
    if let Err(why) = archive.unpack(root.join("owned")) {
        println!("owner: {:?} {why}", why.kind());
    }
    let when = FileTime::from_unix_time(1, 0);
    said("missing link", filetime::set_symlink_file_times(root.join("none"), when, when));
    Ok(())
}

fn times(root: &Path) -> io::Result<()> {
    let path = root.join("timed");
    File::create(&path)?.write_all(b"t")?;
    let when = FileTime::from_unix_time(1_600_000_000, 5);
    filetime::set_file_mtime(&path, when)?;
    let read = FileTime::from_last_modification_time(&fs::metadata(&path)?);
    println!("{read} {} {} {}", read.unix_seconds(), read.nanoseconds(), read == when);
    filetime::set_file_times(&path, FileTime::from_unix_time(7, 0), FileTime::zero())?;
    let meta = fs::metadata(&path)?;
    println!("{:?}", FileTime::from_last_access_time(&meta));
    println!("{:?}", FileTime::from_last_modification_time(&meta));
    filetime::set_file_atime(&path, when)?;
    filetime::set_symlink_file_times(&path, when, when)?;
    let system = FileTime::from_system_time(UNIX_EPOCH - Duration::from_millis(1500));
    println!("{system} {}", system < FileTime::now());
    said("missing", filetime::set_file_mtime(root.join("none"), when));
    Ok(())
}

fn main() -> io::Result<()> {
    // The same name for both builds: some messages have the path in them.
    let root = std::env::temp_dir().join("guizo-archive-test");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root)?;
    fs::write(root.join("on-disk"), "from the disk\n")?;
    let data = build(&root)?;
    println!("{}", data.len() % 512);
    list(&data)?;

    let out = root.join("out");
    Archive::new(&data[..]).unpack(&out)?;
    println!("{}", fs::read_to_string(out.join("a/link"))?);
    println!("{}", fs::read(out.join("old.txt"))?.len());
    let meta = fs::metadata(out.join("a/hello.txt"))?;
    println!("{}", FileTime::from_last_modification_time(&meta).unix_seconds());
    for entry in Archive::new(&data[..]).entries()? {
        let mut entry = entry?;
        if entry.path()?.starts_with("old.txt") {
            entry.unpack(root.join("one"))?;
        }
    }
    println!("{}", fs::read_to_string(root.join("one"))?);

    said("cut", first(&data[..700]));
    let mut bad = data.clone();
    bad[0] ^= 1;
    said("checksum", first(&bad));
    said("noise", first(&[7u8; 1024]));
    said("climb", header(0, 0o644).set_path("../up"));
    said("absent", Builder::new(Vec::new()).append_path(root.join("none")));
    let mut small = header(9, 0o644);
    let mut builder = Builder::new(Vec::new());
    said("long name", small.set_path("y".repeat(300)));
    said("short body", builder.append_data(&mut small, "s", &b"123"[..]));
    times(&root)?;
    more(&root, &data)?;
    fs::remove_dir_all(&root)
}
