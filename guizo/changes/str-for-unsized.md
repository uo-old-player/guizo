### Changed

- A function `fn f<T: ?Sized + Trait>(value: &T)` takes a `&str` or a slice for a trait of any crate, not only of the standard library. The trait needs an impl for the references to what implements it, `impl<T: ?Sized + Trait> Trait for &T`, or one impl for all types that asks for nothing but standard traits. `serde::Serialize` is one, so `serde_json::to_string("a")` compiles.
- `IndexMap<String, _>` finds a key by a `&str`, and `serde_json` compares a `&Value` with a `&str`.
