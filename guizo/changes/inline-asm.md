### Added

- `core::arch::asm!`, in part, in programs for x86-64 Linux: `in`, `out`, `lateout`, `inout`, `inlateout` and `const` operands, registers by name or by class, and most options. rustc assembles the text when the program is linked, so it has to be in `PATH`. Nothing says what the text does, so a program with one gets no verdict, and the error of a proof says why. The reading of the operands is from Danger, by Jack Danger.
