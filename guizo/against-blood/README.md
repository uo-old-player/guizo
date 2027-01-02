# Guizo beside Blood and Rust

The same programs, given to three compilers on one machine: [Guizo](../../README.md), [Blood](https://github.com/anomalyco/blood) and [Rust](https://www.rust-lang.org). [Guizo and Blood](../docs/GUIZO_AND_BLOOD.md) says what each language promises. This folder is what you can run.

<!-- results -->
Seen in [run 53029336810](https://github.com/guizo-project/guizo/actions/runs/53029336810). Guizo v0.1.0-alpha.7, Blood 0.0.28 and Rust 1.100.1, on Intel(R) Xeon(R) 6975P-C, 10 rounds.

### The same fault in each language

| The fault | Rust | Blood | Guizo |
|---|---|---|---|
| Memory used after it was given back | Refused before it runs | Refused before it runs | Refused before it runs |
| A view that outlives what it looks at | Refused before it runs | Refused before it runs | Refused before it runs |
| A view kept while the list grows | Refused before it runs | Refused before it runs | Refused before it runs |
| Two threads that write one number | Refused before it runs | Refused before it runs | Refused before it runs |
| An index past the end | Built. It stops when it runs | Built. It stops when it runs | **Refused before it runs** |
| A sum that does not fit | Built. It runs and gives a wrong answer | Built. It stops when it runs | **Refused before it runs** |
| A division by zero | Built. It stops when it runs | Built. It stops when it runs | **Refused before it runs** |
| A sort that loses a number, against its promise | Built. It runs and gives a wrong answer | Built. It stops only on the input that shows the fault | **Refused before it runs** |
| A bill split that loses a cent, against its promise | Built. It runs and gives a wrong answer | Built. It stops only on the input that shows the fault | **Refused before it runs** |

### Seconds of processor time

| Program | Rust | Blood | Guizo | Guizo beside Blood |
|---|--:|--:|--:|---|
| Planets that pull each other (`f64`) | 0.69 | 0.64 | 0.92 | 1.4 times as slow |
| The norm of a matrix (`f64`) | 0.38 | 0.45 | 0.48 | about the same |
| Turning permutations over | 1.73 | 1.85 | 1.65 | **1.1 times as fast** |
| Multiplying two matrices | 0.29 | 0.29 | 0.29 | about the same |
| Sorting 5 million numbers | 0.12 | 0.09 | 0.12 | 1.2 times as slow |
| Counting words in a map | 0.59 | 0.52 | 0.36 | **1.5 times as fast** |
| The same, with a map that a stranger cannot slow down | 0.57 | 0.65 | 0.36 | **1.8 times as fast** |
| Reading and writing a tree of JSON | 0.19 | 0.20 | 0.13 | **1.5 times as fast** |

### Seconds until a program is built or checked

The program has 5,884 lines.

| What is timed | Rust | Blood | Guizo |
|---|--:|--:|--:|
| A build to give to others, from nothing | 0.32 s | 0.91 s | 0.17 s |
| The same, after a change of one line | 0.23 s | 0.27 s | 0.17 s |
| A build to try something, from nothing | 0.18 s | 0.48 s | 0.04 s |
| The same, after a change of one line | 0.11 s | 0.17 s | 0.04 s |
| Every check of the language, and for Guizo every proof, from nothing | 0.10 s | 0.15 s | 5.32 s |
| The same, after a change of one line | 0.05 s | 0.04 s | 2.33 s |

The eight programs above take 80 to 212 KB with Guizo, 108 to 157 KB with Blood, 338 to 368 KB with Rust.
<!-- /results -->

## What is compared

- **[`safety`](safety)**<br>Nine faults, each written in the three languages, and beside each the program without the fault. Guizo gets them with `guizo prove`, Rust with `rustc -O`, and Blood with `blood check` and `blood build --release`. What a compiler accepts is run
- **[`speed`](speed)**<br>Eight programs. All must print the same bytes before one is timed, and they take turns. Blood has two maps, so the words are counted with both. The one source for Guizo and Rust is plain Rust
- **[`compile`](compile)**<br>How long a check and a build take, from nothing and after one line changed

## What it does not show

- A fault that is refused here says nothing of every other fault. Guizo has [open faults](../docs/KNOWN_LIMITATIONS.md) of its own.
- A proof is not free. It takes seconds where a check of types takes a fraction of one, and two of the nine programs needed a promise that somebody wrote.
- In a program written for proofs, `guizo build` leaves the checks out, because the proof takes their place. Build such a program without its proof, and it reads past the end of a list and goes on. Blood stops there, and is better at that. A program in Rust's dialect has the checks, and stops too.
- Blood runs on more systems, and its tests with a seed and its tools aren't compared here.
- A hosted machine is shared. A difference of less than a tenth counts as none here.

## Run it yourself

You need Docker, and a folder with the three compilers. [`run.sh`](run.sh) says which. The programs run without a network, and see only this folder, the compilers and what they build.

```sh
guizo/against-blood/run.sh TOOLS NEW_FOLDER
python3 guizo/against-blood/results.py NEW_FOLDER/results.json
```

If a program of Blood here could be written better, please send it: we want to compare with Blood at its best.
