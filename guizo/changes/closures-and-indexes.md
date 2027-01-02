### Added

- In a file `.rs`, `impl Index<I>` and `IndexMut<I>` for `str` and for a slice, with an index type of your own. `char::try_from` takes a `u8`, `alloc::LayoutErr` is there, and `fs::write` takes a reference to a `&str`.

### Fixed

- A chain such as `opt(eof).void()`, of functions that take and give closures, needed a type written out where Rust finds it.
