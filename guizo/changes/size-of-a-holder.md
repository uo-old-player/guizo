### Fixed

- The compiler takes `size_of_val` again of a struct that ends with a `?Sized` parameter. It looked at the reference and refused it.
