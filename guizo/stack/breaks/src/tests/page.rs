// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The example of the page of this library, which has to be the same text. The tests run from `guizo/stack`.

use crate::Versions;

/// How many pages of `size` lines a text needs.
type Pages = fn(lines: u32, size: u32) -> u32;

fn check(pages: &Pages) -> Result<(), String> {
    for (lines, size, expected) in [(0, 10, 0), (25, 10, 3)] {
        let got = pages(lines, size);
        if got != expected {
            return Err(format!("{lines} lines are {got} pages, and not {expected}"));
        }
    }
    Ok(())
}

fn main() {
    let versions = Versions::of((|lines, size| lines.div_ceil(size)) as Pages)
        .with("the last page is left out", |lines, size| lines / size)
        .with("there is always a page more", |lines, size| lines / size + 1)
        .with("a full last page counts twice", |lines, size| if lines == 0 { 0 } else { lines / size + 1 });
    println!("{}", versions.try_check(check));
}

// The page ends here.

#[test]
fn the_page_has_this_example_and_what_it_says() {
    main();
    let page = std::fs::read_to_string("breaks/README.md").expect("run the tests from guizo/stack");
    let code = include_str!("page.rs");
    let code = &code[code.find("/// How many pages").unwrap()..code.find("\n// The page ends here.").unwrap()];
    assert!(page.contains(code), "{code}");
    let versions = |full: Pages| Versions::of((|lines, size| lines.div_ceil(size)) as Pages).with("full", full);
    let full: Pages = |lines, size| if lines == 0 { 0 } else { lines / size + 1 };
    assert_eq!(versions(full).try_check(check).missed, ["full"]);
    // What the page says to add.
    let one_more =
        |pages: &Pages| if pages(20, 10) == 2 { check(pages) } else { Err("20 lines are 2 pages".to_string()) };
    versions(full).try_check(one_more).assert_all_found();
}
