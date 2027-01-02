# cargo guizo

This runs the tests of a program, times it, shows which lines ran, looks for inputs that crash it, and handles packages of more than one crate. It is `cargo rattle` of [Open Rattle](https://github.com/openrattleorg/rattle), changed to work with an installation of Guizo.

**None of its commands proves anything.** A test tries the inputs that somebody wrote. A proof covers every input, and [`guizo prove`](../toolchain/README.md) is the command that checks one. When a test, a measurement or a build here ends well, the command says that nothing was proved.

<!-- A list, because a table of these cells is wider than the page. -->

- **Origin**<br>[openrattleorg/rattle](https://github.com/openrattleorg/rattle), the folder `stack/cargo-rattle`
- **Commit**<br>`a0582d826dd6f805ca2345c12ac156852eceab3c`
- **Licence**<br>Apache-2.0, in [LICENSE](LICENSE)
- **Level**<br>PORTED. It is a program in Python, and no proof is about it
- **Tests**<br>The ones that came with it, without those [named below](#what-was-left-out), and [`test_guizo.py`](tests/test_guizo.py)

A project of Cargo with crates from crates.io starts with [`from-cargo`](../crates/README.md).

## Use it

`guizo test`, `guizo bench`, `guizo coverage` and `guizo fuzz` came with v0.1.0-alpha.5 of [the toolchain](../toolchain/README.md), and need Python 3.11 or later. They call `cargo-guizo`, in the same folder `bin`. The others are commands of `cargo-guizo`. If you have Cargo, `cargo guizo` is the same command.

### With v0.1.0-alpha.4

That version does not have these commands, but its compiler can do what they need. Get this repository, go to the folder of your program, and call the command in the checkout:

```sh
git clone --depth 1 https://github.com/guizo-project/guizo ~/guizo-checkout
cd change
~/guizo-checkout/guizo/cargo/cargo-guizo test
```

It takes the compiler of `~/.guizo`, or of the folder that `GUIZO_HOME` names. `bench`, `coverage` and `fuzz` work in the same way. The run below tried all four so, in the cases of [`cargo.sh`](../ci/cargo.sh) that begin with `checkout`. Where this page says `guizo test change`, that is `cargo-guizo test` in the folder `change`.

### Tests

What follows is what the commands printed in [run 51832971161](https://github.com/guizo-lang/guizo/actions/runs/51832971161), with the compiler of v0.1.0-alpha.4. The program is the one that `guizo new change` makes, with two tests at the end of `src/main.rt`:

```rust
#[cfg(test)]
mod tests {
    use super::change;

    #[test]
    fn a_note_of_twenty() {
        assert!(change(1250, 2000) == 750);
    }

    #[test]
    fn the_exact_price() {
        assert!(change(1250, 1250) == 0);
    }
}
```

```text
$ guizo test change
   Compiling change v0.0.0 (/work/change)

running 2 tests of `change`
test change::tests::a_note_of_twenty ... ok
test change::tests::the_exact_price ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 filtered out

note: nothing was proved. A test covers its own inputs and no others. `guizo prove` is what checks the contracts of a program, for every input.
```

When a test fails, the command ends with status 101. Here the second test asks for 1 cent of change after an exact payment:

```text
$ guizo test wrong
   Compiling wrong v0.0.0 (/work/wrong)

running 2 tests of `wrong`
test wrong::tests::a_note_of_twenty ... ok
test wrong::tests::the_exact_price ... FAILED

---- wrong::tests::the_exact_price: panicked ----

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 filtered out

error: 1 test failed
```

It ends with status 1 if there is no test to run, or if no test has the name that you gave.

### Fewer tests in each run

Three options came after v0.1.0-alpha.7, and so did the rule about what runs again:

- `guizo test --failed` runs only the tests that failed when they last ran, until they pass.
- `guizo test --slowest 5` names the five that took longest. It does not time the examples in comments.
- `guizo test --again` runs every test.

A `#[test]` function that passed is not run again when that could not change its result. It is named, and never counted as passed:

```text
test change::tests::a_note_of_twenty ... not run again
test change::tests::of_a_file ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out; 1 not run again
```

You don't declare what a test reads. The command runs each test under a filter of the kernel, which lets it have memory, write to its output and end. A test that asks for anything else, such as a file, the time, a socket, random bytes or a thread, is stopped at once, started again without the filter, and runs every time. So does a test that failed, one with an `io` clause, and each test of a crate with `extern`, `asm!` or `sysinfo` in its text. What is left can depend on its program, the environment, the limits of the shell and the system, and a change to one of those runs it again.

This works on x86-64 Linux. Elsewhere every test runs. The programs of `tests/` and the examples in comments always do. One thing goes unseen: a test whose result hangs on the address that its memory got.

### A mistake that the tests miss

This program keeps what is over 10.00 of the change. Both tests above still pass, and `guizo test` prints for it what it printed above.

The proof is about every price, so it finds the mistake. The compiler even names a case, 1001 paid for a price of 0, and the command ends with status 1:

```text
$ guizo prove --name change mistake
error: `change` has goals that its tactic doesn't prove
 --> /work/mistake/src/main.rt:5:1
  |
5 | fn change(price: u64, paid: u64) -> u64
  | ^
[...]
    goal returns-clause-nothing_is_kept, line 9 : ⟦price + result ≡ paid⟧ where price = args.price, paid = args.paid, result = if-paid-gt1000.value
      -- change the statement, or bring in a hypothesis that rules out the values shown — `grind_qf`: the goal does not follow.
[...]
      -- at `known.args.paid` = `1001`, `known.args.price` = `0`, `known.if-paid-gt1000.value` = `1000`, `Prim.Native.Nat.◌-◌ known.args.paid known.args.price` = `1001`
[...]
found 1 error
guizo: change is refused: not every proof holds
```

### What a test cannot see

`change` asks its callers for one thing: the price is no more than what was paid. **No test checks a contract**, and a program that was not proved does not stop at an overflow or a bad index. Here a test breaks that promise, the subtraction goes below zero, and the test passes with a wrong number:

```rust
assert!(change(2000, 1250) > 1000000);
```

```text
$ guizo test forbidden
   Compiling forbidden v0.0.0 (/work/forbidden)

running 2 tests of `forbidden`
test forbidden::tests::a_note_of_twenty ... ok
test forbidden::tests::the_exact_price ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 filtered out

note: nothing was proved. A test covers its own inputs and no others. `guizo prove` is what checks the contracts of a program, for every input.
```

In a file with `#![dialect(Rust)]` an overflow and a bad index do stop the program ([the guide](../../rattle/docs/GUIDE.md)), so a test and the fuzzer see them there. The library below has that line.

### What is where

`guizo map` prints what each file of a project declares, and `guizo show` one thing of it: its file and line, its declaration with the contract, and its doc comment. With `--callers` come the lines that use it. Neither compiles anything.

```text
$ guizo show change --callers
src/main.rt:5
    fn change(price: u64, paid: u64) -> u64
        requires { price ≤ paid }
        ensures nothing_is_kept { price + result ≡ paid }

    The change for a price, from what was paid.

    used on 1 line:
      src/main.rt:14  in main  println!("{}", change(1250, 2000));
```

`guizo show Meter::add` asks for the one in `Meter`. `guizo map src --names` leaves the declarations out. Both ask the language server of the toolchain, which goes by names and knows no types. It can take two things of one name for one, and it misses a use through the name of another crate. So `--callers` also lists the other lines that have the word, and says that they may mean something else. The two commands are after v0.1.0-alpha.7, and their idea is from [Blood](https://github.com/anomalyco/blood).

### Warnings

`guizo lint` prints what the compiler finds odd in the crates of the package: a variable, an import or a private item that nothing uses, a `mut` that nothing needs, code that never runs, a name in another style, and some of Clippy's lints. It is `rattle lint`, and [the reference](../../rattle/docs/REFERENCE.md#warnings) lists each one with what it misses. `#[allow(..)]` and `#[deny(..)]` set them in the source. A warning is no failure, unless you add `--deny`: then the command ends with 101. No file is changed.

```text
$ guizo lint
warning: unnecessary parentheses around `if` condition [unused_parens]
 --> src/main.rt:6:8
  |
6 |     if (y == 4) { println!("{}", y); }
  |        ^^^^^^^^
[...]
found 5 warnings
    Finished `lt`: 5 warnings
```

The compiler of v0.1.0-alpha.7 has no such step, and the command says so. A later archive has it.

### One program, many crates

`cargo-guizo build --release --whole-program` optimizes the crates of a program as one, and `run` takes the option too. Measure before you keep it. On a program that calls a small function of another crate 131 million times, five runs took 0.18 to 0.21 s without it and 0.17 to 0.22 s with it, on a computer that did other things too, and the file went from 86,888 to 86,672 bytes. That is no gain in time. A program that calls foreign code is refused.

### Which lines ran

```text
$ guizo coverage change --test
[...]
File          Lines  Missed      Run  Missed lines
src/main.rt       2       1    50.0%  14
Total             2       1    50.0%
```

A line that ran is not a line that is right. In the program with the mistake, all the lines can run and all the tests can pass.

### How long it takes

Each file in `benches/` is a program with a `main`. The next run compares with this one, and says whether the difference is more than noise.

```text
$ guizo bench --sample-size 10 --warm-up-time 0
     Running benches/many.rt
Benchmarking many: Warming up for 0 s (one run)
Benchmarking many: Collecting 10 samples (one run of the program each)
many                    time:   [358.34 µs 380.71 µs 411.22 µs]
                        noise:  17.77% (this run: 17.77%; at least 2%)
Found 1 outlier among 10 measurements (10.00%)
  1 (10.00%) high mild
note: nothing was proved, so the program comes with no guarantee. `guizo prove` is what checks its contracts.
```

### Where the time goes

`guizo profile` builds the program with `--release`, runs it with the [`perf`](https://perfwiki.github.io/) of Linux, and prints its functions by their share of the time. Nothing is added to the program. What follows `--` goes to it.

Without `perf`, it says how to install it. Many systems let only an administrator measure, and then it says so before the program runs:

```text
$ guizo profile
    Finished `release` profile [optimized] target(s) in 0.00s
[...]
cargo guizo: /usr/bin/perf may not measure here: /proc/sys/kernel/perf_event_paranoid is 4. With 2 a user may measure their own programs, and `sudo sysctl kernel.perf_event_paranoid=2` sets that until the machine starts again
```

The machine that it was written on is one of them. So the table was only tried with a script in the place of `perf`.

### Inputs that crash it

A target is a program in `fuzz/fuzz_targets/` that reads the file named by its first argument. This one gives the file to a function that reads texts such as `12 stops`. Its test passes. For a text that ends after the number, it looks one place too far:

```text
$ guizo fuzz run number --seed 1 --max-len 24 --max-total-time 300
INFO: Seed: 1
INFO: 0 seed inputs in fuzz/corpus/number
INFO: guided by coverage: 14 marks
#1	NEW	cov: 8	corp: 1	len: 0
[...]
#46	NEW	cov: 10	corp: 2	len: 13
#64	pulse	cov: 10	corp: 2

==== the program panicked ====
panicked at /work/fare/src/lib.rt:25:59:
index out of bounds
Failing input written to fuzz/artifacts/number/crash-ac3478d69a3c81fa62e60f5c3696165a4e5e6ac4

[...]
```

A run that finds no crash is not a proof that there is none.

### Packages

A package is a folder with a manifest, `Rattle.json`, that names its crates and the packages that it uses. `test` runs the `#[test]` functions of its crates, the programs of its `tests/`, and the examples in its comments:

```text
$ guizo test
   Compiling fare v0.1.0 (/work/fare)

running 4 tests of `fare`
test fare::tests::a_short_ride ... ok
test fare::tests::a_long_ride ... ok
test fare::tests::a_number_before_a_word ... ok
test fare::tests::too_many_stops ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 filtered out

   Compiling fare v0.1.0 (/work/fare)
    Finished `dev` profile target(s) in 0.60s
note: nothing was proved, so the program comes with no guarantee. `guizo prove` is what checks its contracts.

running 1 integration test
test tests/prices.rt ... ok

test result: ok. 1 passed; 0 failed

   Doc-tests fare

running 1 doc test
test src/lib.rt - price (line 6) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 filtered out
note: nothing was proved. A test covers its own inputs and no others. `guizo prove` is what checks the contracts of a program, for every input.
```

`cargo-guizo add` takes one from a folder, a git repository or the address of a `.zip`, writes the SHA-256 of an archive in the manifest, and never runs what it brings.

```text
$ cargo-guizo tree
ride v0.1.0 (/work/ride)
└── fare v0.1.0 (/work/fare)
```

`--why` turns the tree over: it shows who needs a package, up to the program. `--unsafe` says how often the code of each package has the word `unsafe`, and where. Comments and texts do not count. A package without the word can still be wrong, and `guizo prove` is what checks its contracts.

```text
$ guizo tree --unsafe
ride v0.1.0 (/work/ride)
├── low v0.1.0 (/work/low) [2 unsafe]
└── mid v0.1.0 (/work/mid) [no unsafe]
    └── low v0.1.0 (/work/low) [2 unsafe]

low: src/lib.rt:1, src/lib.rt:3
$ guizo tree --why low
low v0.1.0
├── ride
└── mid v0.1.0 (needs 0.1.0)
    └── ride
```

A project can name the packages that may have such code, in `.rattle/config.toml`. The list cannot stand in `Rattle.json`, because Bazel refuses a key there that it does not know.

```toml
[unsafe]
allow = ["low"]
```

From then on `add` and `update` refuse any other package that has it, and change nothing. For a package of an index they fetch the archive first. `tree --unsafe` ends with status 101 if one is there already.

`guizo clean --keep 2G` removes what was written longest ago in `target`, until the rest has that size. The next build makes again what it misses.

### What a package can reach

`guizo tree --can` reads the code of each package and says what it names of the world outside: files, the network, other programs and so on. It builds nothing for that. Here `rates` reads a price from a file, and `fare` only counts:

```text
$ guizo tree --can
ride v0.1.0 (/work/ride)
├── fare v0.1.0 (/work/fare) [nothing found]
└── rates v0.1.0 (/work/rates) [files]

rates
  files at src/lib.rt:5 (std::fs::read_to_string)
```

A project says what each package may do in `.rattle/config.toml`. A package that is not there may do nothing of this list:

```toml
[permissions]
rates = ["files"]
```

From then on `add`, `update`, `build`, `run`, `check` and `test` refuse a package that reaches more. They say where, and which line would allow it. This is the answer after somebody put a connection into `fare`:

```text
$ cargo-guizo build
cargo guizo: refused (permissions): this is more than `[permissions]` of /work/ride/.rattle/config.toml gives:
  fare 0.1.0
    network at src/lib.rt:3 (std::net::TcpStream), src/lib.rt:6 (std::net::TcpStream::connect)
Read that code. If you allow it, put this line below [permissions], in the place of what stands there for the same package:
  fare = ["network"]
Nothing was built
```

`update` also says what a new version reaches and the old one did not, even if you allow it:

```text
cargo guizo: updating rates 0.1.0 -> 0.1.1
cargo guizo: note: rates 0.1.1 reaches more than 0.1.0 did:
  network at src/lib.rt:7 (std::net::TcpStream::connect)
```

Without `[permissions]` none of this happens, and `update` fetches nothing more than before. The code of your own project is never asked.

| Word | What the code names |
|---|---|
| `files` | `std::fs`, the file parts of `std::os`, and methods such as `exists` of a path |
| `network` | `std::net`, and the sockets of Unix. An address alone, such as `IpAddr`, is nothing |
| `programs` | `std::process`, but for the end of the own program |
| `environment` | `std::env` and `env!`, so variables, arguments and the current folder |
| `clock`, `random` | `Instant` and `SystemTime`. `RandomState`, and the random numbers of the system |
| `unsafe` | The word `unsafe`. `unsafe.allow` gives it too |
| `build` | A [library in Rust](#libraries-in-rust), whose build scripts run on your computer |
| `everything` | Code in C (`extern`), `asm!`, `std::os::linux`, which has the calls of the system, a file of code that is not read, or crates of Cargo that are not here. Only this word allows it, and it allows all the others |

**This is a reading of the code. It is no proof, and no box around the program.** It goes by names, with each `use`, each new name and each name that another package hands on followed. It helps you to see a change that you did not expect. Against somebody who hides on purpose, know what gets past it:

- **What it is given.** A package that takes a function, a closure or an open file from you, or from another package, can use it. So it is with a value behind a trait.
- **What it calls.** If `rates` may read files, a package that uses `rates` can read them through it, and only `rates` is named.
- **`unsafe`.** Such code can do all the rest without a name for it. Read `unsafe` as nearly `everything`.
- **A broken contract.** `build` checks no proof. A function that is called against its contract can then damage memory, with no `unsafe` in sight. [`guizo prove`](../toolchain/README.md) is what checks contracts.
- **What is not in the list.** Output, standard input, signals, threads, and how much memory or time a package takes.
- **Other ways to build.** Bazel, and the compiler when you call it yourself, do not read `[permissions]`.

It can also be wrong in the other direction. A method of your own that is called `exists`, in a package that also names `std::path` or `std::fs`, counts as `files`. Code for another system counts too. Tests do not, where a package that uses this one does not get them.

It read the 137 packages of this repository, 25.6 MB, in 18 seconds on one machine, and a second build takes the answer from `~/.cargo-guizo/reach`. The idea of permissions for each package, and the first list of paths, are from [cackle](https://github.com/cackle-rs/cackle) by David Lattimore, which asks the linker and sees what the compiler left in.

### Libraries in Rust

A crate can call a library that `rustc` builds, with all of crates.io below it. The library is a folder of Cargo inside the package, and the manifest names it:

```json
{
  "name": "notes",
  "version": "0.1.0",
  "crates": {
    "notes": {"path": ".", "edition": "2024", "rust": "bridge"}
  }
}
```

The program writes down what it calls. In this one, `bridge` is ten lines over [`rusqlite`](https://crates.io/crates/rusqlite), which brings SQLite in C:

```rust
#[rust_path = "bridge"]
unsafe extern "Rust" {
    type Base: Drop;

    #[rust_name = "Base::in_memory"]
    safe fn in_memory() -> Base;
    #[rust_name = "Base::run"]
    safe fn run(base: &mut Base, text: &str) -> bool;
    #[rust_name = "Base::number"]
    safe fn number(base: &Base, text: &str) -> i64;
}
```

`cargo-guizo build`, `run` and `test` have Cargo build the library, and link the program with it. A library that asks for system libraries gets them, as it would with Cargo.

A library in C needs no crate in Rust between. Put its name on the block that declares its functions, as in `#[link(name = "z")] unsafe extern "C" { .. }`. The linker then looks for `libz`, in its own folders and those of `LIBRARY_PATH`. The library itself has to be installed.

A crate with an [`asm!`](../../rattle/compiler/backend/abi/ffi/README.md#inline-assembly) needs `rustc` in `PATH`, and a C compiler. rustc assembles the text when the program is linked, and what it says of the text is shown. The compiler to download does not have `asm!` yet.

- What can cross is numbers, `bool`, `&str`, slices of numbers, and types of the library, which the program owns or borrows but can't look into. A `Vec` or a `String` can't.
- A panic in the library ends the program.
- Cargo runs the build scripts of what it builds. For a package that came from elsewhere, it only does if your own manifest has `"runs_cargo": ["name of the package"]`.
- It works on Linux. On Windows the command says that it can't.

[A window](../examples/window/README.md) with `winit` and `wgpu` is an example. [Decision 0017](../docs/DECISIONS/0017-libraries-in-rust.md) says why this is there.

**Guizo has no package index.** No command asks one, or sends anything, unless you name an index yourself, with `--index` or in `.rattle/config.toml`. Open Rattle has one, and `cargo rattle` asks it by default.

## Each command

"Same" means that it works as in Open Rattle. No command needed a change in the compiler: those of `cargo rattle` that use an option which only the compiler of Open Rattle has do it on Windows alone. The last column names the case of [`cargo.sh`](../ci/cargo.sh) that ran it with the published compiler.

| Command | Against `cargo rattle` | Case |
|---|---|---|
| `test` | Changed. There, `#[test]` functions need Bazel | `test`, `test-fails`, `package-test` |
| `coverage` | Same | `coverage`, `coverage-test`, `package-coverage` |
| `bench` | Same | `bench`, `bench-again` |
| `fuzz` | Same | `fuzz`, `fuzz-list` |
| `profile` | New here. It runs the `perf` of the system | Only in the tests, with a stand-in for `perf` |
| `build`, `run`, `check` | Same, and they take a folder without a manifest, and [libraries in Rust](#libraries-in-rust) | `build`, `run`, `check` |
| `new`, `init`, `clean`, `pack` | Same. `clean --keep` is new here | `package-new`, `init`, `clean`, `clean-keep`, `pack` |
| `doctor`, `watch` | Same, and they take a folder without a manifest | `doctor`, `watch` |
| `show`, `map` | New here. They ask the server of [`lsp`](../stack/lsp/src/lib.rs) | In the tests, with a stand-in for the server, and in [`try.sh`](../toolchain/try.sh) |
| `lint` | New here. It starts `rattle lint` on each crate of the package | Only in the tests |
| `fmt`, `doc` | New here. `fmt` is the formatter of Rattle, and `doc` the page writer of [`docs`](../stack/docs/src/lib.rs), both of the toolchain | Only in the tests and in [`try.sh`](../toolchain/try.sh) |
| `add`, `remove` | Same for a folder, a git repository and an address, but for `unsafe.allow` and `[permissions]`, which are new here. A name needs an index that you name | `add-path`, `add-archive`, `add-git`, `remove` |
| `lock`, `vendor`, `tree`, `metadata` | Same. `tree --unsafe`, `tree --can` and `tree --why` are new here | The cases with their names, `tree-unsafe` and `tree-why`. `tree --can` only in the tests |
| `update`, `search`, `publish`, `yank` | They need an index that you name | `no-index`, and the tests |
| `toolchain` | Changed. It can link another installation of Guizo | `toolchain-link`, `toolchain-which`, `run-with-toolchain` |
| `install` | Same. It is for a folder with Bazel | Only in the tests |
| `proof-status` | Shows what `rattle.toml` says was proved, and says that it checked nothing | Only in the tests |

## What was left out

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: What. -->

- **`cargo-rattle.cmd` and `windows/launcher.rs`**<br>There is no compiler of Guizo for Windows
- **`GUIDE.md`**<br>It is about the package index of Open Rattle
- **`README.md`**<br>This page takes its place
- **`tests/test_index_round_trip.py`**<br>It asks the validator of that index, which is not here
- **The class `Package` of `tests/test_real_compiler.py`**<br>It is about how Open Rattle packs its compiler. [`try.sh`](../toolchain/try.sh) asks that of the toolchain of Guizo
- **Two tests, in `test_publish.py` and `test_search.py`**<br>They say which index is asked by default, and here there is none

The tests for Windows came along, and the run skips them. The files in `tests/fixtures`, and `tests/resolver.json`, came as they were and have no note, because they are data.

## Not done, or not checked

- **Proofs of packages.** `guizo prove` takes one crate. No command here proves a package that has more, or uses another one. That takes Bazel and [a checkout](../programs/README.md).
- **Bazel.** `test` in a Bazel module, `install` and `proof-status` were not tried with a real Bazel.
- **Cargo.** `cargo guizo` was called as Cargo calls it, and not by Cargo.
- **Other systems.** All of it ran on Ubuntu 24.04, on x86-64. There is no compiler of Guizo for macOS or Windows.
- **The words of the commands.** Some still speak of Bazel where nothing here needs it, as `add` does when it says who fetches an archive.

## Follow the origin

[`take.py`](take.py) took the files, renamed the command in them, and wrote in each what changed. It also merges a later commit:

```sh
git fetch https://github.com/openrattleorg/rattle main
python3 guizo/cargo/take.py FETCH_HEAD
```

It keeps what was changed here, and leaves conflicts in the file. The workflow [`cargo`](../../.github/workflows/cargo.yml) then runs the tests.

## Whose work this is

`cargo-guizo` is nearly all the work of the authors of `cargo rattle`: Copyright 2026 Zdgsd, and its tests Copyright 2026 Open Rattle contributors. The history of the folder up to the commit above names AlxcBTW, noler-projects, Farouk Umar, Schnuffel356, x, Dr Alex Mitre, Justin Leitgeb, ravageops and Sujay Jayakar. Open Rattle is not affiliated with Guizo, and has not endorsed this.
