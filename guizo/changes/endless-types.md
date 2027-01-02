### Added

- In a `.rs` file, the compiler refuses a function that calls itself with a larger type each time, as rustc does. Before, such a program built, and could stop as it ran. It follows the calls inside one crate, and not those of a bound's method, of a `dyn` or by way of another crate.
