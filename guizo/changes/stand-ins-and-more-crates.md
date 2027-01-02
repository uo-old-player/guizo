### Added

- `from-cargo` can put [a stand-in](https://github.com/guizo-project/guizo/blob/main/guizo/crates/README.md#a-stand-in-for-a-crate) in the place of a crate that needs C or assembly, and the project changes nothing. The first is for `zstd` 0.13.
- Patches for `libc`, `memmap2`, `getrandom`, `hashbrown`, `lru`, `base64`, `sha1`, `sha2`, `displaydoc`, `zerofrom` and what is below them. `itoa`, `ryu`, `crc32fast` and `serde_ignored` need none.
- `PathBuf`, `Duration` and `BTreeMap` go over to a crate that stays in Rust. What can't go over is left out with a message, and the rest of the crate still builds.

### Fixed

- `from-cargo` did not build a crate that offers another one with `pub use`, when the project has two versions of that other one.
