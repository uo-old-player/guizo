# 0016. The macros of a crate run in a program of their own, before the compiler

- Status: Accepted
- Date: 2026-12-31

## Context

- [Decision 0010](0010-messages-by-hand.md) refuses procedural macros in the compiler: it would run code of other people while it builds, and a reader would not know what that code wrote before knowing what was proved. It leaves one door open, a program that writes the files.
- Programs that exist depend on crates, and the crates on derives. Of the crates that people ask for first, `serde`, `thiserror`, `clap` and `async-trait` all bring one.
- A crate of macros is an ordinary library on top of `proc-macro2`. With small patches, `proc-macro2`, `quote` and `syn` build with the published compiler, and so do the macros of `serde`, `thiserror`, `async-trait`, `strum` and `bytemuck` (VERIFIED, 2026-12-31).

## Decision

1. The language gets no procedural macros. Decision 0010 stands for that, and for messages that need a proof.
2. [`from-cargo`](../../crates/README.md) builds the crates of macros of a project into a program, `expand`, with the compiler of Guizo. It runs over copies of the sources and writes out what each macro gives. The compiler reads the result.
3. What was changed in a crate is a patch in `guizo/crates/ported`, with the licence of the crate. The crates themselves are not copied into this repository.

## Consequences

- What the compiler reads is plain text on the disk, and anybody can look at it. A proof is about that text.
- A line keeps its number after its macros are written out, so an error still points at the right line of the source.
- `expand` has to know which macro a name leads to, and it decides that by the `use` lines, as text. A macro that comes in by a longer way is not found, and then the compiler says that it does not know the name.
- The patches belong to versions. A new version of a crate needs a look, and nobody promises one.

## Alternatives

- **`cargo expand`, or `rustc -Zunpretty=expanded`.** Considered first, because it exists. It needs the nightly compiler of Rust, and writes out the macros of the standard library too, down to functions of the library that are Rust's own business and that this library does not have.
- **Load the macros into the compiler, as rustc does.** Rejected, for the reason of 0010.
- **Derives by `macro_rules!`.** The language has them, and they are the better way for a type of one's own. They do not read the attributes that `serde` has, and a program that exists would have to change.
