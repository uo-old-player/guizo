### Added

- `from-cargo` adds the bound `Any` to a function of the project that asks for `type_name` of its own type parameter, and `'static` to a closure's parameter `Box<dyn Trait>`. The compiler refuses both without that. In an edition before 2024 it puts `env::set_var` and `env::remove_var` in an `unsafe` block, which that edition does not ask for and the compiler does.
