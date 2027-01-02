### Changed

- With `--release`, a loop that has lost the overflow tests of its sums, and keeps only those of its products, gets one more copy for numbers up to 2^30, where no product overflows. That copy has no such test, so it does four turns at a time, makes a `u64` a float in one step, and divides doubles in pairs. The spectral norm program of the comparison takes a third less time. Larger numbers run as before, no result changes, and a product that overflows still panics.
