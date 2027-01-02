# Learn to prove what your code does

Eight short lessons, from your first promise to a repaired program. You don't need to know anything about proofs or mathematics. If you've written a function and a loop in any language, you can start.

**In 10 minutes** you'll see a checker find a bug that four passing tests missed. That's [lesson 1](1-promise.md).

## Who it's for

- **You write code, and you've never written a proof.** Do the lessons in order.
- **You use AI agents to write code**, and you want to know what a checked promise gives you. Do lessons [1](1-promise.md), [2](2-first-proof.md) and [5](5-what-yes-means.md), then read [8](8-repair.md). Lesson 5 ends with a checklist for proofs that you didn't write.

## The lessons

Rattle is a programming language that looks like Rust. In it, a function can carry promises about what it does. AnTT is the checker that decides whether the promises are kept. [Guizo](../README.md), an independent fork of Rattle, is what you install here: AnTT, and a compiler with the command `guizo`. You can use AnTT without Rattle, and that's how the course starts.

| Lesson | One idea | Needs | Minutes |
|---|---|---|---|
| [1. A promise](1-promise.md) | A test checks one input. A promise covers them all. | AnTT | 10 |
| [2. Your first proof](2-first-proof.md) | A proof is a function that covers every case. | AnTT | 10 |
| [3. Goals and errors](3-goals.md) | Leave a gap, and the checker says what belongs there. | AnTT | 15 |
| [4. Every list](4-induction.md) | A proof can call itself on something smaller. | AnTT | 15 |
| [5. What a yes means](5-what-yes-means.md) | The checker checks the proof. You check the promise. | AnTT | 15 |
| [6. A contract](6-contract.md) | A Rattle function carries its promises with it. | AnTT, and the compiler for part 2 | 10 |
| [7. A loop](7-loop.md) | Find what's true in every round. | AnTT, and the compiler for part 2 | 15 |
| [8. A repair](8-repair.md) | Change the code, and never the promise. | AnTT, and the compiler for part 2 | 15 |

**Why this order?** The first five lessons need only AnTT. "What a yes means" comes before Rattle and not at the end, so you know what a weak promise is before you're asked to repair code without weakening one.

## Get AnTT

There is no ready-made copy of AnTT to download, so you build it. You need [rustup](https://rustup.rs), a C compiler and about 9 GiB of memory. On free hosted x86-64 machines with 4 processors, this project [measured](../docs/STATUS.md) builds of 12 to 17 minutes. The first build also downloads the version of Rust that AnTT uses.

The project builds it on Linux, on x86-64 and ARM64. It has not tried macOS. The [authors of the course](https://github.com/rattlelang/rattle) say that they tried it on an Apple Silicon Mac.

<!-- not run: it builds AnTT, which takes about 15 minutes -->
```sh
git clone --depth 1 https://github.com/guizo-project/guizo
cd guizo/antt
cargo build --release -p antt
cd ..
```

Then, from the folder `guizo`, put `antt` on your path:

<!-- not run: it changes the reader's own shell -->
```sh
export PATH="$PWD/antt/target/release:$PATH"
```

This lasts until you close the terminal. In a new one, go to the folder `guizo` and run that line again.

## Get the lessons

If you built AnTT this way, you have them already. Otherwise, this gets only the lessons and AnTT's library. It uses `git`. First go to a folder where you want to keep your work. The commands below use your home folder.

<!-- not run: it downloads from GitHub -->
```sh
cd ~
git clone --depth 1 --filter=blob:none --sparse https://github.com/guizo-project/guizo
cd guizo
git sparse-checkout set guizo/learn antt/lib antt/third_party
```

Then go to the folder where the AnTT files are, and check that everything works:

<!-- not run: the check below is the same -->
```sh
cd guizo/learn/antt
```

<!-- run: exit 0 -->
```console
$ antt check lights.antt
lights.antt: 3 declaration(s) admitted, 0 rejected, 0 with holes; …
```

If you see `0 rejected`, you're ready for [lesson 1](1-promise.md). Run all the `antt` commands in this folder.

If it doesn't work, or stops working in a new terminal:

- **`command not found: antt`** means that this terminal doesn't know where AnTT is. Run the `export PATH` line from [Get AnTT](#get-antt) again.
- **`cannot read lights.antt`** means that you're in another folder. Go back to `guizo/learn/antt`, inside the folder `guizo` that you downloaded.

## How a lesson works

Each lesson has one idea, a file to run, a mistake to make on purpose, and an exercise. Edit the files in `antt/` with any text editor. The solutions are in [`solutions/`](solutions). Try first, but look when you're stuck for more than ten minutes.

- **To start a file again**, run `git checkout lights.antt`, with the name of your file.
- **To type a symbol** such as `→` or `≡`, copy it from the lesson or from another line in the file. Most exercises don't need any new ones.
- **`…` in the output** marks text that we left out. The end of the last line is about saved results, and it can be different each time.
- **A `warning`** about a name that nothing uses isn't an error.
- **`note` lines** are advice from the checker. You can skip them.

| Symbol | Read it as |
|---|---|
| `ℕ` | the whole numbers 0, 1, 2, … |
| `→` | "gives back", or "if … then" between two statements |
| `(n : ℕ) →` | "for every whole number `n`" |
| `≡` | "is equal to" |
| `≤` | "is at most" |
| `×`, `⊎` | "and", "or" |

## The compiler

You only need it for the second part of lessons 6, 7 and 8. You don't have to build it: the [Guizo toolchain](../toolchain/README.md) is a ready-made compiler with its proved library, for x86-64 Linux. It needs a processor with AVX2 (the level x86-64-v3), `bash`, `tar`, `sha256sum` and `zstd` or `gzip`.

<!-- not run: it installs the toolchain in your home folder -->
```sh
curl -fsSL https://guizo-lang.org/install.sh | sh
export PATH="$HOME/.guizo/bin:$PATH"
```

The [toolchain page](../toolchain/README.md) says how to check where the archive comes from before it runs, and how to remove it. On Windows, it says to use WSL 2, where it has not been tried. It doesn't run on a Mac.

The programs of lessons 6, 7 and 8 are in the folder [`rattle/`](rattle), so you have them with the lessons. Without the compiler, you can still do the first part of each lesson and read the second. The output is there.

## How we check this course

A script runs the commands in these lessons, makes the same edits as you, and compares what's printed with what the lesson shows. It also checks that each exercise is refused until it's solved, and that a solution doesn't change the promises. Continuous integration runs it when the course changes.

From the top of the repository:

<!-- not run: this is the script itself -->
```sh
python3 guizo/learn/check.py
```

It checks links into the rest of the repository, so it needs all of it, and fails in the small copy from [Get the lessons](#get-the-lessons). It also needs Python 3.9 or later and `antt` on your path. It reads your copy of the lesson files, so run it before you change them, or it reports your changes as wrong. Without `guizo` on your path, it says which parts it didn't check.

## Whose work this is

Rishi Jindal wrote this course in [rattlelang/rattle](https://github.com/rattlelang/rattle), a modified version of Rattle, at commit `5df780472f4eddcf3474e9d632e3d56067ed9c72`, under the Apache License 2.0. Guizo changed how it is installed, proves the Rattle parts with `guizo` and a published compiler, and checks them in its own workflow. The authors of the course say that the idea of checking a tutorial's output came from the first-proof pages of [rattle-foundation](https://github.com/rattle-foundation/rattle) and [openrattleorg](https://github.com/openrattleorg/rattle).
