### Added

- `.github/scripts/model_hardware.py` compares the models of x86-64 and ARM64 with the processor that it runs on, one instruction at a time, and has to find a wrong rule that it plants. It is Open Rattle's, by noler-projects. On an AMD Ryzen 7 5800H, on 2026-12-30, it compared 4,609 forms of x86-64 instructions in 147,488 runs. None differed, and it found the planted rule in 87 places. It left out 146 forms: 145 that the encoder has no bytes for, and `syscall`. ARM64 has not run yet.
