// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

mod both;
mod page;

use crate::{Clock, Environment, Files, How, Kind, Left, Memory, Output, World, every_crash, every_failure};
use std::io::{self, ErrorKind};
use std::time::Duration;

#[test]
fn what_is_written_can_be_read() {
    let world = Memory::new();
    world.make_folder("notes").unwrap();
    world.write("notes/a.txt", b"one").unwrap();
    world.append("notes/a.txt", b" two").unwrap();
    world.append("notes/b.txt", b"new").unwrap();
    assert_eq!(world.read("/notes/./../notes/a.txt").unwrap(), b"one two");
    assert_eq!(world.list("notes").unwrap(), ["a.txt", "b.txt"]);
    world.rename("notes", "old").unwrap();
    assert_eq!(world.files(), ["old/a.txt", "old/b.txt"]);
    assert_eq!((world.kind("old").unwrap(), world.kind("notes").unwrap()), (Some(Kind::Folder), None));
    world.write("old/a.txt", b"3").unwrap();
    assert_eq!(world.text("old/a.txt").unwrap(), "3");
}

#[test]
fn a_file_in_a_world_that_is_made_has_its_folders() {
    let world = Memory::new().with_file("/etc/app/a.conf", "x = 1").with_file("b", [0xFF, b'b']);
    assert_eq!(world.files(), ["b", "etc/app/a.conf"]);
    assert_eq!(world.text("b").unwrap(), "\u{FFFD}b");
    assert!(world.calls().is_empty(), "the test itself is not counted");
    world.restart(Left::Synced);
    assert_eq!(world.text("etc/app/a.conf").unwrap(), "x = 1");
}

#[test]
fn the_clock_goes_on_only_when_somebody_waits() {
    let world = Memory::new().with_time(Duration::from_secs(1000));
    assert_eq!((world.now(), world.ticks()), (Duration::from_secs(1000), Duration::ZERO));
    world.sleep(Duration::from_secs(86_400));
    assert_eq!((world.now(), world.ticks()), (Duration::from_secs(87_400), Duration::from_secs(86_400)));
}

#[test]
fn the_environment_and_the_output_are_those_of_the_test() {
    let world = Memory::new().with_variable("NAME", "Ana").with_arguments(&["-v", "file"]);
    let greet = |world: &dyn World| -> io::Result<()> {
        world.complain(&format!("{} arguments\n", world.arguments().len()))?;
        world.say(&format!("Hello, {}\n", world.variable("NAME").unwrap_or_default()))
    };
    greet(&world).unwrap();
    assert_eq!((world.said().as_str(), world.complained().as_str()), ("Hello, Ana\n", "2 arguments\n"));
    assert_eq!(world.variable("name"), None);
    assert_eq!(world.calls(), ["complain \"2 arguments\\n\"", "say \"Hello, Ana\\n\""]);
}

#[test]
fn the_call_that_is_named_fails_and_no_other() {
    let world = Memory::new();
    world.fail_at(2, How::Nothing);
    world.write("a", b"1").unwrap();
    assert_eq!(world.write("a", b"22").unwrap_err().kind(), ErrorKind::Other);
    assert_eq!(world.text("a").unwrap(), "1");
    world.write("a", b"333").unwrap();
    assert_eq!(world.calls(), ["write a, 1 bytes", "write a, 2 bytes: failed", "write a, 3 bytes"]);
}

#[test]
fn a_write_can_stop_in_the_middle() {
    let world = Memory::new().with_file("a", "old text").with_file("log", "1 ");
    world.fail_at(1, How::Half);
    assert!(world.write("a", b"new and longer").is_err());
    assert_eq!(world.text("a").unwrap(), "new and");
    world.fail_at(2, How::Half);
    assert!(world.append("log", b"2 3 ").is_err());
    assert_eq!(world.text("log").unwrap(), "1 2 ");
    // What is no write does nothing.
    world.fail_at(3, How::Half);
    assert!(world.remove("a").is_err());
    assert!(world.bytes("a").is_some());
}

/// What each kind of power cut leaves of an old file that got more bytes and of a new one in a folder.
#[test]
fn a_power_cut_keeps_what_was_synced_and_what_the_test_says() {
    for (left, old, new) in [
        (Left::Synced, "abcd", None),
        (Left::All, "abcdEFGH", Some("12345678")),
        (Left::Names, "abcd", Some("")),
        (Left::Bytes, "abcdEFGH", None),
        (Left::HalfOfTheBytes, "abcdEF", None),
        (Left::NamesAndHalfOfTheBytes, "abcdEF", Some("1234")),
    ] {
        let world = Memory::new().with_file("d/old", "abcd").with_file("d/gone", "x");
        world.append("d/old", b"EFGH").unwrap();
        world.write("d/new", b"12345678").unwrap();
        world.remove("d/gone").unwrap();
        world.restart(left);
        assert_eq!(world.text("d/old").as_deref(), Some(old), "{left:?}");
        assert_eq!(world.text("d/new").as_deref(), new, "{left:?}");
        assert_eq!(world.bytes("d/gone").is_none(), new.is_some(), "{left:?}");
    }
}

#[test]
fn what_is_synced_outlives_any_power_cut() {
    for left in Left::EACH {
        let world = Memory::new().with_file("a", "1");
        world.write("a.new", b"22").unwrap();
        world.sync("a.new").unwrap();
        world.rename("a.new", "a").unwrap();
        world.sync("/").unwrap();
        world.restart(left);
        assert_eq!((world.files(), world.text("a").unwrap().as_str()), (vec!["a".to_string()], "22"), "{left:?}");
        // The second cut takes nothing either: what came back is on the disk.
        world.restart(Left::Synced);
        assert_eq!(world.text("a").unwrap(), "22");
    }
}

#[test]
fn nothing_works_without_power() {
    let world = Memory::new().with_file("a", "1");
    world.power_off_at(2, How::Nothing);
    world.write("a", b"2").unwrap();
    assert!(world.read("a").is_err());
    assert!(world.write("a", b"3").is_err());
    assert!(world.say("x").is_err());
    world.restart(Left::All);
    assert_eq!(world.read("a").unwrap(), b"2");
    assert_eq!(world.said(), "");
}

/// Moves a note into another folder: copy, then remove.
fn move_note(world: &impl Files, checks: bool) -> io::Result<()> {
    let note = world.read("in/note")?;
    let written = world.write("out/note", &note);
    if checks {
        written?;
    }
    world.remove("in/note")
}

fn note_is_somewhere(world: &Memory) -> Result<(), String> {
    let whole = |path: &str| world.text(path).as_deref() == Some("remember");
    if whole("in/note") || whole("out/note") { Ok(()) } else { Err("the note is lost".to_string()) }
}

fn with_note() -> Memory {
    Memory::new().with_file("in/note", "remember").with_file("out/other", "")
}

#[test]
fn every_failure_finds_the_call_whose_failure_loses_something() {
    let run = |checks: bool| {
        every_failure(with_note, |world| {
            // The error is not that of the test.
            let _ = move_note(world, checks);
            note_is_somewhere(world)
        })
    };
    let good = run(true);
    good.assert_passed();
    // Without a failure, each of three calls, the write in the middle, and one after the last.
    assert_eq!(good.runs, 1 + 3 + 1 + 1);
    let bad = run(false);
    let found: Vec<_> = bad.broken.iter().map(|it| (it.call, it.how)).collect();
    assert_eq!(found, [(Some(2), How::Nothing), (Some(2), How::Half)]);
    assert_eq!(
        bad.to_string(),
        "6 runs, 2 went wrong\nwith call 2 failing: the note is lost\n  1. read in/note\n  \
         2. write out/note, 8 bytes: failed\n  3. remove in/note"
    );
}

#[test]
fn a_test_that_is_wrong_without_a_failure_says_so() {
    let report = every_failure(Memory::new, |_| Err("no".to_string()));
    assert_eq!((report.runs, report.broken.len(), report.broken[0].call), (2, 1, None));
    assert!(!report.passed());
}

#[test]
fn a_test_without_an_end_is_not_a_test_that_passed() {
    let report = every_failure(Memory::new, |world| {
        for _ in 0..2_001 {
            let _ = world.kind("a");
        }
        Ok(())
    });
    assert!(report.stopped && report.broken.is_empty() && !report.passed());
}

#[test]
fn every_crash_finds_the_copy_that_was_not_synced() {
    let move_and_sync = |world: &Memory| -> io::Result<()> {
        world.write("out/note", &world.read("in/note")?)?;
        world.sync("out/note")?;
        world.sync("out")?;
        world.remove("in/note")
    };
    every_crash(with_note, |world| drop(move_and_sync(world)), note_is_somewhere).assert_passed();
    let report = every_crash(with_note, |world| drop(move_note(world, true)), note_is_somewhere);
    // It is only lost if the old name is gone and the new file is not whole.
    assert!(!report.broken.is_empty());
    for broken in &report.broken {
        assert_eq!(broken.call, None, "{broken}");
        assert!(matches!(broken.left, Some(Left::Names | Left::NamesAndHalfOfTheBytes)), "{broken}");
    }
}

#[test]
fn what_the_world_did_before_the_test_is_not_counted() {
    let begin = || {
        let world = Memory::new();
        world.make_folder("d").unwrap();
        world.write("d/a", b"1").unwrap();
        world
    };
    let report = every_failure(begin, |world| world.read("d/a").map(drop).map_err(|it| it.to_string()));
    assert_eq!((report.runs, report.broken.len(), report.broken[0].call), (3, 1, Some(1)));
    assert_eq!(report.broken[0].calls, ["read d/a: failed"]);
}

/// Tries again after 1 s, 2 s, 4 s and so on.
fn read_patiently(world: &(impl Files + Clock), path: &str) -> io::Result<Vec<u8>> {
    let mut wait = Duration::from_secs(1);
    loop {
        match world.read(path) {
            Err(_) if wait < Duration::from_secs(60) => world.sleep(wait),
            other => return other,
        }
        wait *= 2;
    }
}

#[test]
fn a_minute_of_waiting_takes_no_time() {
    let world = Memory::new();
    assert_eq!(read_patiently(&world, "late").unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!((world.ticks(), world.calls().len()), (Duration::from_secs(63), 7));
}

#[test]
fn threads_can_share_a_world() {
    let world = Memory::new();
    std::thread::scope(|scope| {
        for name in ["a", "b", "c"] {
            let world = &world;
            scope.spawn(move || {
                for _ in 0..50 {
                    world.append(name, b"x").unwrap();
                }
            });
        }
    });
    assert_eq!(world.calls().len(), 150);
    assert!(["a", "b", "c"].iter().all(|it| world.bytes(it).unwrap().len() == 50));
}
