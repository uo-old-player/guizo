// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The example of the page of this library, which has to be the same text. The tests run from `guizo/stack`.

use crate::{Files, Memory, every_crash};
use std::io;

/// Puts new settings in the place of the old ones. It works on every machine whose power never goes.
fn save(files: &impl Files, text: &str) -> io::Result<()> {
    files.write("app/settings.new", text.as_bytes())?;
    files.rename("app/settings.new", "app/settings")
}

fn main() {
    let begin = || Memory::new().with_file("app/settings", "size = 1");
    let report = every_crash(
        begin,
        |world| drop(save(world, "size = 2")),
        |world| match world.text("app/settings").as_deref() {
            Some("size = 1" | "size = 2") => Ok(()),
            other => Err(format!("the settings are {other:?}")),
        },
    );
    println!("{report}");
}

// The page ends here.

/// What the page says to do about it.
fn save_and_sync(files: &impl Files, text: &str) -> io::Result<()> {
    files.write("app/settings.new", text.as_bytes())?;
    files.sync("app/settings.new")?;
    files.rename("app/settings.new", "app/settings")?;
    files.sync("app")
}

#[test]
fn the_page_has_this_example_and_what_it_says() {
    main();
    let page = std::fs::read_to_string("world/README.md").expect("run the tests from guizo/stack");
    let code = include_str!("page.rs");
    let code = &code[code.find("/// Puts new").unwrap()..code.find("\n// The page ends here.").unwrap()];
    assert!(page.contains(code), "{code}");
    let begin = || Memory::new().with_file("app/settings", "size = 1");
    let look = |world: &Memory| match world.text("app/settings").as_deref() {
        Some("size = 1" | "size = 2") => Ok(()),
        other => Err(format!("the settings are {other:?}")),
    };
    let said = every_crash(begin, |world| drop(save(world, "size = 2")), look).to_string();
    assert!(page.contains(&said), "{said}");
    every_crash(begin, |world| drop(save_and_sync(world, "size = 2")), look).assert_passed();
}
