### Added

- Patches for `tokio`, `rayon`, `clap`, `uuid`, `rand`, `log`, `fancy-regex`, `hmac` and what is below them. `chrono` and `semver` need none.
- Stand-ins for `ureq` 2 and 3, `rusqlite`, `ring`, `self-replace` and `sys-locale`. [The README of the crates](https://github.com/guizo-project/guizo/blob/main/guizo/crates/README.md#a-stand-in-for-a-crate) says what each leaves out.
- The part of a stand-in that Guizo builds can depend on crates of crates.io.
- `cargo-guizo` searches as deep as `#![recursion_limit = "256"]` in a crate asks for, as Cargo does.
