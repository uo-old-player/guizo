### Added

- `from-cargo` takes calls of `open`, `fcntl`, `ioctl`, `syscall` and the other functions of `libc` that make a system call and have a variable number of arguments. It writes the words that a call leaves out.
- `tempfile` 3 and `ctrlc` 3 build through a stand-in, and there are patches for `once_cell` 1.21.4, `wait-timeout` 0.2.1, `filetime` 0.2.29 and `regex` 1.13.1.
- `from-cargo` rewrites what the crates of a project say with `?Sized` where the compiler wants a type with a size: a function or a type that takes a `dyn` through a reference, a name for a slice, and `size_of_val` of a slice.
- `caps[1]` and `caps["name"]` work for the `Captures` of `regex`.

### Fixed

- `cargo-guizo` gives the compiler more steps for a constant in a package with `.rs` files, since a crate can ask `rustc` for any number of them. A table that a `const fn` makes stopped the build.
- `std::io::Error::last_os_error()` gave no error of a function of `libc` in a package that `from-cargo` made.
