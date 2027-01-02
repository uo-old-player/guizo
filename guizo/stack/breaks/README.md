# A test for your test

A check that never failed says little: it may look at the wrong thing. `breaks` runs a check on versions of a piece of code that each have a fault, and names those that it lets pass.

```rust
use breaks::Versions;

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
```

```text
2 of 3 faults found
  no check finds: a full last page counts twice
```

The check asks for no text of which the last page is full. With `(20, 10, 2)` in its list, it finds all three.

Build it from the root of this repository, with [the toolchain](../../toolchain/README.md): `guizo/stack/build.sh pages.rs pages breaks`. In a test, write `versions.try_check(check).assert_all_found()`.

## What it looks at

- **Each fault has to be found.** The report names those that are not.
- **The right version has to pass.** A check that refuses everything finds every fault, and is worth nothing.
- **For the right reason, if you say which.** `with_words` takes some words that the check has to say about a fault. If only checks that say something else find it, the report tells so.
- **Which checks do nothing.** `try_checks` takes several, with their names, and lists those that find none of the faults.

An empty list of faults does not pass.

## Where it stops

- You write the faults. Nothing makes them for you out of the code.
- A check gives back what is wrong, as a `Result`. One that panics ends the program with Guizo, where nothing can catch a panic.
- A check that never comes back on some fault keeps the test waiting.

## Where the idea comes from

From `verify.breaks` and `assert_all_break` of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it is here. There each fault is a proof that failed, and the token that repeats it is kept. Looking at the right version too, and at the checks that find nothing, was added here.
