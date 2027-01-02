### Fixed

- `from-cargo` brings the files outside the folder of a crate that `#[path]`, `include!`, `include_str!` and `include_bytes!` name, with the modules under them.
- `from-cargo` keeps the older rule about `impl Trait` for a crate of an edition before 2024: what a function returns holds only the lifetimes that its bounds name.
- `from-cargo` takes `size_of_val(value)` and `align_of_val(value)` where `value` is a `&mut T`.
- `from-cargo` writes the tests of `#[tokio::test]` in the form that `guizo test` finds.
- `from-cargo` leaves an ordinary `#[test]` below a `use super::*` to the compiler, where it took it for the one of `tokio`.
