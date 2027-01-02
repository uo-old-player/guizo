### Added

- Patches for `quick-xml`, `wayland-scanner`, `zerocopy-derive`, `font-types`, `zeno`, `const-oid`, `find-msvc-tools`, `tinystr`, `type-map` and `stable_deref_trait`, for `getrandom` 0.3.4, `smallvec` 1.16.6 and `block-buffer` 0.12.1, and for `bytemuck` with its boxes.

### Fixed

- `from-cargo` takes `some_macro!(..);` where items stand, with a procedural macro of a crate. The semicolon stayed behind, and no item may be one.
- `from-cargo` finds the real crate behind a stand-in when the project has two versions of that crate, as `toml` 0.8 and `toml` 1.
- `from-cargo` takes `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/..", "/file"))`, a path in more than two parts.
- `from-cargo` leaves `Debug` out of what a struct derives when its `&T` became a `&dyn Trait` that shows nothing.
