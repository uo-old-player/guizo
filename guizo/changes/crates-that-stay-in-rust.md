### Added

- A crate of a project of Cargo can stay in Rust, with `built-by = "rustc"` in its `[package.metadata.guizo]`. `from-cargo` writes the crate that calls it, for functions with numbers, texts, `Vec`, `Option`, `Result` and types of the crate. The same source builds with Cargo and with Guizo. [The page](https://github.com/guizo-project/guizo/blob/main/guizo/crates/README.md#a-crate-that-stays-in-rust) says what can go over.

### Fixed

- `from-cargo` changed the names of features that have the name of a `cfg` as a part.
- The program of `from-cargo` that runs macros did not build for a project that has no crate on `syn` 3.
