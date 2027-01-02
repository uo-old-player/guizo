### Added

- In a `.rs` file, an `io::Error` keeps the error that it was made from. `get_ref`, `into_inner`, `downcast` and `source` find it. The error inside is freed only by `into_inner` and `downcast`. There is no `get_mut`.
