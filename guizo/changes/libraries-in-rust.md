### Added

- A crate in `Rattle.json` can name a library of Cargo, as in `"rust": "bridge"`. `cargo-guizo` has Cargo build it with `rustc`, and links the program with it, so a program can use `wgpu`, `winit`, `rusqlite` or `ring` behind an interface of its own. [An example](https://github.com/guizo-project/guizo/tree/main/guizo/examples/window) opens a window.
- `cargo-guizo test` runs the tests of a crate that calls libc.
