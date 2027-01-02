// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

/// `guizo/ci/stack-programs.sh` builds the example and compares what it says. The tests run from `guizo/stack`.
#[test]
fn the_page_has_the_example() {
    let read = |path: &str| std::fs::read_to_string(path).expect("run the tests from guizo/stack");
    let example = read("examples/longest_word.rs");
    let code = &example[example.find("use allocations").unwrap()..];
    assert!(read("allocations/README.md").contains(code), "{code}");
}
