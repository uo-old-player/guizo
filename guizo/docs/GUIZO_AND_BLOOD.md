<!-- Copyright 2026 Caio Figueirôa -->
<!-- SPDX-License-Identifier: Apache-2.0 -->

# Guizo and Blood, side by side

[Blood](https://github.com/anomalyco/blood) is a young language for fast native programs, under the MIT license. People ask which of the two to use. This page answers with what each project says of itself, and with what we measured.

What it says of Blood comes from its own pages and source at [commit 63a0c19](https://github.com/anomalyco/blood/tree/63a0c19c18d48c8789183b847d10446208451af2), version 0.0.28, read on 31 December 2026. Each line links to the sentence. What it says of Guizo links to the row, the test or the record that shows it. Both projects change every week: [tell us](https://github.com/guizo-project/guizo/issues) if a line is wrong, and it gets corrected.

## In short

**Choose Guizo when a mistake must not reach the program.** You write what a function promises, and `guizo prove` writes the program only if a proof shows that the promise holds for every input. In Blood, contracts "are checked while the program runs. [They are not proofs](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/.github/SECURITY.md#L31)", and its ownership checker "[still accepts some unsafe programs](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/.github/SECURITY.md#L28)".

**Choose Guizo when you know Rust.** The source is Rust's, much of its standard library is there, and [some crates of Cargo build](../crates/README.md). Blood has a syntax and packages of its own.

**Choose Blood when you work on a Mac, or want a native interface or a finished set of everyday tools today.** It is ahead there, and [the list below](#where-blood-is-ahead) says where.

Neither is ready for work that matters. Blood calls itself "[early pre-alpha](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/README.md#L20)", and Guizo is an alpha that no person has audited, with [known ways to fool its checker](KNOWN_LIMITATIONS.md).

## What you can be sure of

| | Blood | Guizo |
|---|---|---|
| **A promise on a function** | `requires` and `ensures` are [checked while the program runs](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/.github/SECURITY.md#L31). A broken one stops the program | [Proved for every input](FEATURES.md) before there is a program. A broken one is named, and no program is written |
| **Safe code that corrupts memory** | [Known gaps](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/.github/SECURITY.md#L28), with no list of them | Ruled out by the proof when you use `guizo prove`, if [what is taken on trust](GUARANTEES.md#taken-on-trust) is right. Each open fault [is listed](KNOWN_LIMITATIONS.md). `guizo build` proves nothing, and says so |
| **A promise on what the whole program reads and writes** | We found none | [Proved for `cat`](../../rattle/tests/programs/cat/src/main.rt), byte by byte |
| **A program that never panics** | We found no such promise | [Proved for `cp`](../../rattle/tests/programs/cp/src/main.rt), except when memory runs out |
| **Threads** | The compiler limits [what a task can share](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/concurrency.md#L32) | A proved program has no undefined behavior [in any order of its threads](../../rattle/docs/THREAT_MODEL.md) |
| **An example to look at** | Its `compress` is tested | [A zlib compressor and decompressor](../../rattle/examples/zlib/README.md), proved down to the machine code: what you pack comes back equal. It came with Rattle |
| **A sum that does not fit** | [Stops the program](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/traps.md#L19) | Stops the program, or is proved not to happen |
| **A second opinion** | A checker of certificates inside the compiler, "[not a proof assistant](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/compiler/prove/README.md#L5)" | [Two checkers](GUARANTEES.md), written apart, read the same proofs |
| **The archive that you download** | A SHA-256 | A SHA-256 and [a signed statement](https://guizo-lang.org/install/#first) of the run that made it |

## The language

| | Blood | Guizo |
|---|---|---|
| **Syntax** | Its own | Rust's, with contracts beside the code |
| **`dyn`, associated types, generic methods in a trait** | [None](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/traps.md#L41) | [All three](FEATURES.md) |
| **Patterns on a slice or a range** | [None](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/language.md#L25) | [Both](FEATURES.md) |
| **A closure that captures, kept in a field** | [Refused](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/ownership.md#L32) | [Works](FEATURES.md), in a box |
| **`+` for a type of your own** | [Built in only](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/language.md#L41) | [Works](FEATURES.md) |
| **Lifetimes** | [No syntax for them](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/ownership.md#L3): the checker works them out | As in Rust |
| **Code that exists already** | C, by a declaration | C, crates that `rustc` builds, and [some crates of Cargo](../crates/README.md) with no change |

## Tests

| | Blood | Guizo |
|---|---|---|
| **Tests of tasks** | One order of the tasks for each seed, [in simulated time](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/concurrency.md#L6) | [Every order that the tasks can take](../stack/runtime/README.md), in simulated time, and the first one that breaks the test runs again |
| **Made input, shrunk to a small example** | [Yes](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L13), for any type that can be drawn | [`check`](../community/testing/crates/check/README.md), with proved contracts, for bytes, integers and text |
| **Fuzzing** | [By a flag of the test](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L39) | [`guizo fuzz`](../cargo/README.md), led by coverage |
| **Coverage by lines** | We found none | [`guizo coverage`](../cargo/README.md) |
| **A proof in the place of a test** | No | Yes |
| **Every state of a design** | [Yes, with progress and linearizability](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L67) | [`model`](../stack/model/README.md): the same three, and the shortest way to a broken promise |
| **Files and a clock in memory, with failures** | [Yes, and a network too](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/std/sim/net.blood#L6) | [`world`](../stack/world/README.md): files, clock, environment and output, and a loop that makes each call fail in its turn. No network |
| **A limit on what is allocated** | [Yes](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/perf.md#L44) | [`allocations`](../stack/allocations/README.md) |
| **A test for the test** | [Yes](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L74) | [`breaks`](../stack/breaks/README.md) names each fault that a check lets pass |
| **Only what failed, the slowest, and nothing twice** | [Yes](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L44) | [`guizo test`](../cargo/README.md) has `--failed` and `--slowest`, and says how many tests it did not run again |

## Measured side by side

The same programs go to Guizo, Blood and Rust on one public machine: nine faults, eight programs to time, and how long a check and a build take. [The page of the comparison](../against-blood/README.md) has the tables, the sources, and the command to run it all yourself. It shows where Blood is faster too.

In [the run of 31 December 2026](../measurements/against-blood-run-53029336810.json), with v0.1.0-alpha.7 and Blood 0.0.28:

- **Faults.** Guizo refused all nine before the program ran. Blood refused four, stopped in three when the program ran, and in the last two only on the input that shows the fault.
- **Speed.** Guizo was faster in four of the eight programs, Blood in two, and two were about the same.
- **Builds.** 0.17 seconds with Guizo and 0.91 with Blood, for 5,884 lines from nothing.
- **Checks.** 5.32 seconds with Guizo, which has every proof in them, and 0.15 with Blood, which proves nothing about what a program computes.

## Where Blood is ahead

- **Two of the eight programs.** Planets that pull each other took Guizo 1.4 times as long, and sorting numbers 1.2 times.
- **Machines.** Its compiler runs on [macOS, Linux on x86-64 and ARM64, and Windows as an experiment](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/README.md#L54). Guizo's runs on Linux on x86-64 alone. From there it makes programs for Linux on ARM64, where [all 665 of a public run passed](../measurements/arm64-run-53001688287.json), and for Windows, where [574 passed and 12 are known to differ](../measurements/windows-run-53010959776.json). Nothing about those programs is proved.
- **Checks after a small change.** It reports [about 0.2 seconds in 3.6 million lines](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/README.md#L25). We have no measurement at that size.
- **Safe by default.** Its checks are always on. In Guizo the strong promise takes `guizo prove`: the language of Rattle, built without a proof, can corrupt memory.
- **Packages that you download.** They [reach no file, no network and no native code](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/.github/SECURITY.md#L29) unless you say so. In Guizo a project has to ask for that, with [`[permissions]`](../cargo/README.md#what-a-package-can-reach). It then goes by the names in the code, and that page says what gets past it.
- **Libraries.** Its repository has 94 packages, made to fit together. Ours has fewer, and most of them are tested and not proved.
- **Native interfaces.** It draws windows on the GPU, and we do not.
- **Encryption for real use.** It wraps [AWS-LC](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/README.md#L229), a library that people audited. Guizo's own is an experiment.
- **Tools.** A linter that [corrects what it finds](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/upgrading.md#L81), a debugger that [stops at a line](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/editors/textmate/README.md#L46), [new code swapped into a running program](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/ffi.md#L49), a [trace of a test that failed](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/testing.md#L43), and [a command that rewrites your code](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/docs/guide/upgrading.md#L39) for a new version. The formatter is the exception: Blood says that it "[is not implemented yet](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/compiler/drive/cli_parse.blood#L1546)", and Guizo has one.

## What we did about it

We read Blood to learn from it, and this list is work and not a verdict. These came from that reading:

- **[Tests in every order that the tasks can take](../stack/runtime/README.md)**, since Blood tries one order for each seed.
- **[`model`](../stack/model/README.md), [`world`](../stack/world/README.md), [`allocations`](../stack/allocations/README.md) and [`breaks`](../stack/breaks/README.md)**, four libraries for tests. `world` makes each call to the system fail in its turn.
- **[`number`](../stack/number/README.md), [`retry`](../stack/retry/README.md), [`zip`](../stack/zip/README.md), [`xml`](../stack/xml/README.md) and [`mcp`](../stack/mcp/README.md)**, with a limit on what a stranger sends.
- **[In the command](../cargo/README.md)**: `lint`, `show`, `map`, `guide`, `profile`, `test --failed` and `--slowest`, `tree --unsafe`, `--can` and `--why`, and `clean --keep`. A project can refuse a package with `unsafe` code, or one that reaches files or the network, if it did not allow that.
- **[Files for Neovim, Helix, Sublime Text and Zed](../stack/lsp/editor)**. We have not opened those four editors with them yet.

The commands are in this repository, and in the download from v0.1.0-alpha.8 on.

Blood is "[not taking outside pull requests](https://github.com/anomalyco/blood/blob/63a0c19c18d48c8789183b847d10446208451af2/README.md#L254)". Guizo [takes yours](https://github.com/guizo-project/guizo/contribute), and each correction carries the name of who wrote it.

Guizo is not affiliated with Blood or with Anthropic. AI agents wrote most of what the fork added.
