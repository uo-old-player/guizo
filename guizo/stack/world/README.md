# A world for a test

`world` gives a program its files, clock, environment and output as one value. On a machine that value is `System`. In a test it is `Memory`, which touches nothing outside of the test, and which breaks when you ask it to.

This program writes its settings to a new file, and then gives it the name of the old one:

```rust
use std::io;
use world::{Files, Memory, every_crash};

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
```

`every_crash` runs it with the power going at each call, in the middle of each write, and after the end:

```text
24 runs, 2 went wrong
with the power going after the end, and Names left: the settings are Some("")
  1. write app/settings.new, 8 bytes
  2. rename app/settings.new to app/settings
```

The new name was on the disk before the bytes, so the settings are empty. The cure is `files.sync("app/settings.new")?` before the `rename`, and `files.sync("app")?` after it. With both, every run passes.

Build it from the root of this repository, with [the toolchain](../../toolchain/README.md): `guizo/stack/build.sh settings.rs settings world`.

## What is here

- **`World`** is four traits together: `Files`, `Clock`, `Environment` and `Output`. A function can ask for only those that it needs. Threads can share a `Memory`.
- **`every_failure`** runs a test once for each call that it makes, with that call failing, and names the call after which the test found something wrong. A write fails in two ways: with nothing done, and in the middle.
- **`every_crash`** does the same with the power. After each cut it tries six ways in which a disk can keep or lose what was not synced.
- **`fail_at`** and **`power_off_at`** do it for one call. `calls`, `files`, `text` and `said` show what was done.
- The clock of `Memory` stands still until somebody sleeps, and then it jumps. A test of an hour of waiting ends at once.

A run that ended before each call had its turn does not count as passed.

## Where it stops

- A program has to use these traits in the place of `std::fs`. Calls that go past them are not seen.
- Files are read and written whole, by their path. There are no open files, links, permissions, locks or sockets.
- After a power cut all names that were not synced are there, or none is, and so it is with the bytes: all, half or none. A real disk can keep some and lose others.
- A program that tries again for ever, without an end, never ends once the power is off.
- The tests make 2,400 calls by chance to `Memory` and to the real files of Linux, and both say the same, errors too. Nothing is proved.

## Where the idea comes from

From `std.sys.MemFs` and `std/sim/fs.blood` of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it is here. Blood has more in its disk: open files, links, locks, and a disk that tears a sector. It has a network in memory too.
