### Fixed

- Three tests had both a `main.rs` and a `main.rt`, so Bazel planned no test of the compiler. A test of the tools now looks for that.
