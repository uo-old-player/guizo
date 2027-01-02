# coilcsv

Reads and writes CSV in [Rattle](https://github.com/anthropics/rattle), with contracts that say exactly what each function returns.

```rust
let records = read(b"name,size\r\ncoil,\"2,5\"\r\n", b',')?; // [["name", "size"], ["coil", "2,5"]]
let text = write(&records, b';');                          // b"name;size\r\ncoil;2,5\r\n"
```

> [!WARNING]
> **Rattle proves every contract here, but Rattle itself is an unaudited research preview with known holes.** Its front end is trusted and not verified, and these specifications have had no independent review.

| Function | Promises |
|---|---|
| `read(text, separator)` | Gives records exactly if [`IsCsv`](coilcsv/specs/Csv.antt) says that the text stands for them. So it takes all CSV, refuses everything else with `None`, and no text has two meanings |
| `fault(text, separator)` | `None` exactly if the text is CSV. Otherwise how many bytes at the front could still begin CSV, as [`FaultsAt`](coilcsv/specs/Csv.antt) says: the next byte is where the error is, and if they are all of the text, it ends too soon |
| `write(records, separator)` | Gives exactly the text that [`written`](coilcsv/specs/Csv.antt) describes, with quotes only where they are needed. If every record has a field, the text is CSV for the same records, so `read` gives them back |

Fields are bytes, so any encoding that contains ASCII works. Neither function panics, and both end. The time grows with the length of the text, but this is not proved.

## What counts as CSV

It is the format of [RFC 4180](https://www.rfc-editor.org/rfc/rfc4180), with three choices:

- Lines may end with LF alone, and a field may have any byte.
- The separator is up to you, as long as it isn't a quote, CR or LF.
- An empty line is a record with one empty field. `write` puts quotes there, since nothing at the end of a text is no record.

`read` is strict: quotes inside a field without quotes, anything between a closing quote and the separator, and a CR alone are errors. Records may have different numbers of fields. A byte order mark isn't taken out.

## To do

- [x] Prove that reading follows the grammar in both directions ([`ReadLaws`](coilcsv/proofs/ReadLaws.antt))
- [x] Prove that what is written reads back ([`WriteLaws`](coilcsv/proofs/WriteLaws.antt))
- [x] Plant the bugs of [`bugs.py`](tests/bugs.py), and require that the proofs refuse each ([`refused.py`](tests/refused.py))
- [x] Say where the error is, by the most bytes that could still begin CSV ([`FaultsAt`](coilcsv/specs/Csv.antt))
- [ ] Read piece by piece, without a vector for each field

## Checks

`ci/verify.sh` runs the first four. GitHub [runs all five](.github/workflows/ci.yml) where its machine has enough memory for Rattle, and [`prove_locally.sh`](ci/prove_locally.sh) does on your own, and can show the result at the commit. [`logic.py`](tests/logic.py) needs no Rattle: it takes the contracts out, tests what is left as ordinary Rust, and plants bugs that the tests have to find.

1. [`check_policy.py`](ci/check_policy.py) refuses build files that skip proofs, assume axioms or call foreign code, and proofs that nothing checks.
2. `bazel build //...` checks the proofs.
3. `bazel test //...` runs the unit tests.
4. [`differential.py`](tests/differential.py) compares the executable with Python's `csv`, for all short texts out of the bytes that matter and for random ones. Python reads much that isn't CSV, so a regular expression says what is. The proofs don't replace this, since Rattle's front end is trusted and not verified.
5. [`refused.py`](tests/refused.py) plants bugs in the source, and fails unless the proofs refuse each. `prove_locally.sh` and GitHub run it after the others, in their own copy, since it changes files.

## Using it

Rattle itself has no package registry. Copy the folder `coilcsv/` to your own Bazel workspace, and add `//coilcsv` to the `deps` of your crate. The build then checks the proofs on your side too.

## Building

You need x86-64 Linux with AVX2 and 16 GiB of memory.

```sh
ci/install_toolchain.sh ~/rattle   # gets Rattle, its compiler and Bazel, and writes user.bazelrc
ci/verify.sh
```

Rattle has no releases yet, so the compiler is [our build](https://github.com/iluebbe/coilback/releases/tag/toolchain-3237c14) of the commit in [`toolchain/pin.env`](toolchain/pin.env), which also has its hash. To trust nobody, [bootstrap it](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) yourself, in hours and with 32 GiB of memory, put it in `~/rattle/rattle/build/rattle`, and write its hash there.

## License

[Apache License 2.0](LICENSE), the same as Rattle. [`NOTICE`](NOTICE) says whose work this is. This project isn't by Anthropic.
