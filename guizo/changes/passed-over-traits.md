### Fixed

- A method call finds the method of `T` through a `&T` where a trait with an argument, such as `With<U>`, has an impl for all types whose own bound fails for `&T`. It took that impl and then refused the call.
