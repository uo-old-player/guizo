### Added

- `from-cargo` puts a file of the crate in the place of an `include!` that names it.

### Fixed

- `from-cargo` reads which macros a crate has when the crate writes its derives with a `macro_rules!`, as `zerocopy-derive` and `derive_more-impl` do, when a comment shows one, as in `rustversion`, and when one is there for the tests of its own crate alone, as in `pastey`. It stopped with an error of Python, or with one of the compiler, before.
- A name such as `r#Rust`, which is no keyword, is read as `Rust` in the crates of a project. The macro of `document-features` need not run any more, since it writes text for the pages alone, and a `cfg` that is off may ask for a file that the build script did not write.
