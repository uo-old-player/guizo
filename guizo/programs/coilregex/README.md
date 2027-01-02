# coilregex

This library finds the first match of a regular expression in a text, and its longest end. It was written and proved in Rattle by another project. This one added counts like `{2,5}` and the signs `^` and `$`, with their proofs. [`print_matching_lines`](../print_matching_lines/README.md) uses it.

<!-- A list, because a table of these cells is wider than the page. -->

- **Origin**<br>[iluebbe/coilregex](https://github.com/iluebbe/coilregex)
- **Commit**<br>`5699f986b129d503f6bdb610dc2fe2850ac99053`
- **Licence**<br>Apache-2.0, with the origin's own [LICENSE](LICENSE). Its NOTICE says: Copyright 2026 the coilregex authors.
- **What was taken**<br>The whole folder `coilregex` of the origin: `src`, `specs`, `proofs` and `BUILD.bazel`. Its command line program, its scripts and its other tests were left there.
- **What was changed**<br>Counts, `^` and `$` were added to the code, the specs, the proofs and the tests. Each file starts with a note that says where it came from and what changed. Without the note, a file whose note says that nothing else changed has the bytes of the origin.
- **What was added**<br>This page, the [mistakes](mistakes), and three files of proofs: [CountLaws](proofs/CountLaws.antt), [PatternLaws](proofs/PatternLaws.antt) and [PlaceLaws](proofs/PlaceLaws.antt)

## What is proved

| Function | What the proof says |
|---|---|
| `Regex::new` | It takes the patterns that [specs/Syntax.antt](specs/Syntax.antt) describes, and gives `None` for every other text. |
| `matches` | It says whether the expression stands for the whole text, by [specs/Meaning.antt](specs/Meaning.antt). |
| `find` | It gives where the first match starts, and the last place where a match from there ends. With `^` it counts only matches that start with the text, and with `$` only those that end with it. It gives `None` only if there is none. |

Every function is `#[total]`: it does not panic, and it ends.

[Run 51729082800](https://github.com/cfigueiroa/guizo/actions/runs/51729082800) checked the proofs of the origin on 2026-12-25 with the published compiler of this project, and ran the tests that came with the library ([record](../../measurements/programs-run-51729082800.json)). The proofs were accepted and the tests pass (MEASURED). That run is older than counts, `^` and `$`. Their proofs were accepted by the compiler of `0.1.0-alpha.7` on 2026-12-29, on one computer, and no run has a record of it yet.

Each file in [`mistakes`](mistakes) changes one place of the code, and the compiler refused each one: a `$` that is forgotten, a part that may occur too often.

## Patterns

| Pattern | Stands for |
|---|---|
| `a` | This byte, if it is no sign with a meaning of its own |
| `.` | Any byte but the end of a line |
| `\d` `\w` `\s` | A digit, a letter, digit or `_`, and a space. `\D` `\W` `\S` stand for any other byte |
| `\n` `\r` `\t` `\.` | The end of a line, a carriage return, a tab, and the sign itself |
| `[a-z_]` `[^a-z_]` | One of these bytes, or any other |
| `ab` `a\|b` `(a)` | One after the other, one of the two, a group |
| `a*` `a+` `a?` | Any number, at least one, at most one |
| `a{3}` `a{2,}` `a{2,5}` | This often, at least so often, between the two |
| `^a` `a$` | It has to start where the text does, or to end where the text does |

It works on bytes, so `.` takes one byte of a longer UTF-8 character. Groups may nest 100 deep.

These are refused, and not taken to mean something else:

- **A `^` or `$` that is not at the very start or end of the pattern**, such as `(^a)`. A pattern with one has no bar outside of a group either: `^a|b` means `(^a)|b` to others, so write `^(a|b)`.
- **A count that makes a part too large.** A part with a count is written out, so `a{3}` is as large as `aaa`. Written out, it may have 1,000 bytes, dots and brackets, and no number in it is above 1,000. This keeps a short pattern like `((a{1000}){1000}){1000}` from taking all the memory.
- **Two counts in a row**, such as `a{2}{3}`, and `a{2}?`, which means something else to others. `(a{2}){3}` is taken.

`matches` looks at the whole text anyway, so a `^` or `$` changes nothing there.

## What was not checked here

- **Its speed, as a proof.** The code visits each part of the expression once for each byte of the text, so a pattern like `(a*)*b` can't make it slow. This follows from how it is built, and no proof says it.
- **That a pattern means what it means to others.** No proof can say it. On 2026-12-29 the library and the [`regex`](https://docs.rs/regex/1.13.2/regex/) crate of Rust, version 1.13.2, got the same 200,000 drawn patterns and texts, byte by byte. For the 125,201 that are patterns here, both had a match for the same texts, with the same start and the same longest end (MEASURED, on one computer, without a record). The texts had at most 16 bytes. The origin compares its program with a slow search in Python and with Python's `re`, and this project did not run that. It also compared the lines that `print_matching_lines` prints with those of `grep -E` ([how](../print_matching_lines/README.md#how-it-was-compared-with-grep)).

## Using it

```python
deps = ["//coilregex"],  # in the BUILD.bazel of the program
```

```rust
let time = coilregex::Regex::new(br"([01]\d|2[0-3]):[0-5]\d")?;
time.find(b"at 07:30, 12")  // Some((3, 8))
```
