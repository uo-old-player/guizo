# 0017. A program can keep libraries in Rust, behind an interface that it writes

- Status: Accepted
- Date: 2026-12-31

## Context

- [Decision 0016](0016-macros-before-the-compiler.md) lets the compiler build crates, each with a patch where it needs one. That works for crates of data and text. It doesn't for `wgpu`, `winit`, `ring` or a bundled SQLite: they are large, they call C or assembly, and a patch for each of the crates below them would never end.
- A program that exists has a few such libraries and much code of its own. Nobody moves it to another compiler in one step.
- The compiler can already call functions that `rustc` built, by `extern "Rust"` blocks. It took Bazel, or five commands by hand.

## Decision

1. A crate in `Rattle.json` can name a folder with a library of Cargo, in `"rust"`. `cargo guizo` then has Cargo build it, and links the program with it.
2. The program writes down what it calls. What crosses is what the compiler allows: numbers, `bool`, `&str`, slices of numbers, and types that it owns or borrows and can't look into.
3. Cargo runs build scripts, which are programs of other people. For the project itself that is what `cargo build` does too. A package that came from elsewhere doesn't get it, unless the project names that package in `"runs_cargo"`.
4. In a project of Cargo, a crate says in its own manifest that `rustc` builds it, and `from-cargo` writes the calls. What the compiler has no way to pass goes over as bytes, by a file that both sides have.
5. For a crate of crates.io that many projects use, this repository can have a stand-in: the names of that crate, with the real one behind them in Rust. The project changes nothing. A stand-in says which part of its crate it has.

## Consequences

- A program can move one crate at a time, with the rest behind an interface. The same source builds with Cargo too.
- A value that goes over as bytes is copied, so an interface of many small calls with such values is slow.
- No verdict covers such a program. It is linked with `--unproved`, and the command says that nothing was proved.
- A panic doesn't cross. One in the Rust library ends the program.
- It works on Linux alone.

## Alternatives

- **Patch those crates too.** It stays the way for a crate that is small enough, since then one compiler reads all of the program. For `wgpu` it would be a project larger than this one.
- **Bindings to C.** Many of these libraries have no interface in C, and one would have to be written and checked by hand.
- **Two programs that talk.** It works today, and is the better way when one of them must stay proved.
