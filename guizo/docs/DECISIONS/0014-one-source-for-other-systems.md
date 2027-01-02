# 0014. A program for macOS or Windows is built by rustc, from the source that Guizo builds for Linux

- Status: Accepted
- Date: 2026-12-30

## Context

- The compiler has a verdict for x86-64 Linux alone. The logic, the model of the processor and the model of the kernel are of that system (VERIFIED, [the trusted base](../TRUSTED_COMPUTING_BASE.md)).
- [Issue 158](https://github.com/cfigueiroa/guizo/issues/158) asks how one source can serve macOS on ARM64 and Windows as well, so that a team need not keep two versions of a program. It names three ways: a back end for each system, Rust or C written from the MIR, and programs that stay in what both languages have.
- The core of Open Rattle, which this version takes, compiles for `x86_64-windows` as an unproved preview: a person builds that compiler alone, with a machine of each system, and most of `std`'s system calls answer `ENOSYS` there ([its page](../../../rattle/docs/windows.md)). It has nothing for macOS. macOS promises no stable numbers for its system calls, so a back end would have to go through its C library, which is foreign code for a verdict.
- The libraries of `guizo/stack` are plain Rust files. `guizo/ci/stack.sh` builds each with the compiler of Guizo and with `rustc`, and compares what the tests say.
- `guizo/stack/examples/csv_to_json.rs` reads its input, uses two of those libraries, and ends with a status. With its six cases in `guizo/ci/one-source.sh`, the program that `rustc` built on macOS 27.2 on ARM64 gave the wanted text and status in all six, and so did those of Guizo and of `rustc` on x86-64 Linux (MEASURED, 2026-12-30, by hand on one machine of each).

## Decision

A program that has to run on macOS or on Windows stays in the part that both languages have: a `.rs` file with no contract, over `core`, `alloc`, `std` and libraries of the same kind. Guizo builds it for x86-64 Linux, and `rustc` for every other system.

## What is promised

| System | Built by | What it promises | What it does not |
|---|---|---|---|
| Linux on x86-64 | Guizo | What `guizo build` and `guizo check` say of it | Nothing new |
| macOS on ARM64 | `rustc` | That the same source compiles, and that `one-source.sh` gets the same answers | A verdict. A proof about the Linux program says nothing of this one |
| Windows on x86-64 | `rustc` | The same, once a hosted run has passed there: **nobody has run it yet** | A verdict |
| Linux on ARM64 | `rustc` | As for Windows | A verdict |

## Consequences

- It costs no work in the compiler, and one source is kept.
- Such a program cannot use `ensures`, `requires`, a `.rt` file or a crate that has one. What is to be proved goes in a crate of its own that only the Linux build uses, or is left out.
- All 68 libraries of `guizo/stack` compile with `rustc` 1.100.1 on macOS on ARM64 (MEASURED, 2026-12-30, by hand). Their tests did not run there, so a library that asks Linux itself, through `/proc`, `epoll` or a raw system call, may compile and still fail when it runs. Only what `one-source.sh` asks of `csv` and `json` is known to answer as on Linux.
- Paths, ends of lines and the names of signals differ between systems, and nothing here hides that. A program that depends on them needs cases for each system.
- The workflow `one-source` asks the hosted machines for the same answers. It has not run yet.

## What would change this

- A model of Windows or of macOS under the logic. Then a back end could have a verdict, and would be worth its cost.
- The preview for Windows running the tests of `std`. Then Guizo could build there too, and say that nothing is proved.

## Alternatives

- **A back end for each system.** The most work, and with no model of the system it ends where `rustc` already is: a program without a proof.
- **Rust or C written from the MIR.** A new part of the compiler to trust and to keep, and also with no proof below the MIR. It would serve programs with contracts, which this decision does not. It can come later on top of this one.
