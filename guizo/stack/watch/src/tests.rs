// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::watcher::{IN_Q_OVERFLOW, translate};
use crate::{Change, CutShort, Event, Record, Watcher, records};

static FOLDERS: AtomicUsize = AtomicUsize::new(0);

/// A new folder of its own.
fn folder() -> PathBuf {
    let number = FOLDERS.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("watch-{}-{}", std::process::id(), number));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir(&path).unwrap();
    path
}

/// All that is there to read now.
fn drain(watcher: &mut Watcher) -> Vec<Event> {
    let mut all = Vec::new();
    loop {
        let some = watcher.read().unwrap();
        if some.is_empty() {
            return all;
        }
        for event in some {
            all.push(event);
        }
    }
}

/// The name and what happened, of each event about a name.
fn changes(events: &[Event]) -> Vec<(OsString, Change)> {
    let mut found = Vec::new();
    for event in events {
        if let Event::Changed { name, change, .. } = event {
            found.push((name.clone(), *change));
        }
    }
    found
}

fn bytes(watch: i32, mask: u32, name: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&watch.to_ne_bytes());
    out.extend_from_slice(&mask.to_ne_bytes());
    out.extend_from_slice(&7u32.to_ne_bytes());
    out.extend_from_slice(&(name.len() as u32).to_ne_bytes());
    out.extend_from_slice(name);
    out
}

#[test]
fn records_are_read_from_bytes() {
    let mut given = bytes(1, 0x100, b"a\0\0\0");
    given.extend_from_slice(&bytes(2, 0x400, b""));
    assert_eq!(
        records(&given).unwrap(),
        vec![
            Record { watch: 1, mask: 0x100, cookie: 7, name: b"a" },
            Record { watch: 2, mask: 0x400, cookie: 7, name: b"" },
        ]
    );
    assert_eq!(records(b"").unwrap(), Vec::new());
}

#[test]
fn a_record_that_is_cut_short_is_refused() {
    let whole = bytes(1, 0x100, b"abc\0");
    for length in 1..whole.len() {
        assert_eq!(records(&whole[..length]), Err(CutShort { at: 0 }), "{} bytes", length);
    }
    let mut two = whole.clone();
    two.extend_from_slice(&whole[..10]);
    assert_eq!(records(&two), Err(CutShort { at: whole.len() }));
    assert_eq!(records(&bytes(1, 0x100, b"abcd")), Err(CutShort { at: 0 }));
}

#[test]
fn lost_events_are_an_event() {
    let given = bytes(-1, IN_Q_OVERFLOW, b"");
    let mut folders = Vec::new();
    let mut events = Vec::new();
    let mut moved = Vec::new();
    translate(&records(&given).unwrap(), &mut folders, &mut events, &mut moved);
    assert_eq!(events, vec![Event::Lost]);
}

#[test]
fn a_new_file_is_made_and_written() {
    let dir = folder();
    let mut watcher = Watcher::nonblocking().unwrap();
    watcher.add(&dir).unwrap();
    assert_eq!(drain(&mut watcher), Vec::new());
    fs::write(dir.join("a"), "text").unwrap();
    let name = OsString::from("a");
    assert_eq!(changes(&drain(&mut watcher)), vec![(name.clone(), Change::Made), (name, Change::Written)]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_file_replaced_by_rename_moves_in() {
    let dir = folder();
    fs::write(dir.join("a"), "old").unwrap();
    fs::write(dir.join("a.new"), "new").unwrap();
    let mut watcher = Watcher::nonblocking().unwrap();
    watcher.add(&dir).unwrap();
    fs::rename(dir.join("a.new"), dir.join("a")).unwrap();
    let events = drain(&mut watcher);
    assert_eq!(
        changes(&events),
        vec![(OsString::from("a.new"), Change::MovedOut), (OsString::from("a"), Change::MovedIn)]
    );
    let mut cookies = Vec::new();
    for event in &events {
        if let Event::Changed { cookie, .. } = event {
            cookies.push(*cookie);
        }
    }
    assert_eq!(cookies[0], cookies[1]);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_deleted_folder_is_gone_once() {
    let dir = folder();
    let mut watcher = Watcher::nonblocking().unwrap();
    watcher.add(&dir).unwrap();
    fs::remove_dir(&dir).unwrap();
    assert_eq!(drain(&mut watcher), vec![Event::Gone { folder: dir }]);
}

#[test]
fn a_moved_folder_is_gone_and_not_watched() {
    let dir = folder();
    let other = folder();
    let mut watcher = Watcher::nonblocking().unwrap();
    watcher.add(&dir).unwrap();
    let new = other.join("moved");
    fs::rename(&dir, &new).unwrap();
    assert_eq!(drain(&mut watcher), vec![Event::Gone { folder: dir }]);
    fs::write(new.join("a"), "text").unwrap();
    assert_eq!(drain(&mut watcher), Vec::new());
    fs::remove_dir_all(&other).unwrap();
}

#[test]
fn a_removed_folder_says_nothing() {
    let dir = folder();
    let mut watcher = Watcher::nonblocking().unwrap();
    watcher.add(&dir).unwrap();
    watcher.remove(&dir).unwrap();
    fs::write(dir.join("a"), "text").unwrap();
    assert_eq!(drain(&mut watcher), Vec::new());
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn only_a_folder_can_be_added() {
    let dir = folder();
    fs::write(dir.join("a"), "text").unwrap();
    let mut watcher = Watcher::nonblocking().unwrap();
    assert!(watcher.add(&dir.join("a")).is_err());
    assert!(watcher.add(&dir.join("missing")).is_err());
    fs::remove_dir_all(&dir).unwrap();
}
