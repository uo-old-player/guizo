# Versions

This library reads, writes and compares version numbers as [Semantic Versioning 2.0.0](https://semver.org) defines them. It uses only `core` and allocates nothing. Rishi Jindal wrote and proved it in another fork of Rattle.

<!-- A list, because a table of these cells is wider than the page. -->

- **Origin**<br>[rattlelang/rattle](https://github.com/rattlelang/rattle), `rattle/examples/versions`
- **Commit**<br>`5a1a478e69408eed64200e5a4d260dc3e14aecb4`. The library came with `28d87b5d9e4416b65150ae35ed0f4e7135d366fe`.
- **Licence**<br>Apache-2.0, Copyright 2026 Rattle contributors, with a copy of the [LICENSE](LICENSE)
- **What was taken**<br>`src`, `specs` and `proofs`, and the cases of its tests
- **What was changed**<br>Each file starts with a note that says where it came from and what changed. Two comments of [specs/Order.antt](specs/Order.antt) now say what the standard says of build metadata. The program that tested the library became the tests in [src/tests.rt](src/tests.rt), which [src/lib.rt](src/lib.rt) names.
- **What was added**<br>This page, `BUILD.bazel` for this module and the folder `mistakes`

## What is proved

[specs/Text.antt](specs/Text.antt) says how a version is written, and [specs/Order.antt](specs/Order.antt) which one comes first. Those are the files to read to know what the library promises.

| Function | What the proof says |
|---|---|
| `read` | If it gives a version, the text is how that version is written. If it gives `None`, no version whose three numbers have at most 64 bits is written like that. |
| `write` | If the names of the version are valid, it writes how the version is written. It always has room if `out` has 64 bytes more than the names. |
| `compare` | It gives the order of the specification. [proofs/Order.antt](proofs/Order.antt) shows that the order is total, and that a version is equal only to itself. |

Reading what was written gives the same version ([proofs/Again.antt](proofs/Again.antt)). The functions do not panic, and they end.

## What is not proved

- **That the specification is the standard.** Compare them yourself. The proofs check the order against eight examples of section 11.
- **The order of build metadata.** Under the standard, versions that differ only in that have the same precedence. Here one of them comes first, as in the Rust crate [semver](https://github.com/dtolnay/semver), so that only a version itself is equal to it. A program that needs the precedence of the standard has to compare two versions with `build` empty.
- **Names that are not valid.** `write` takes them, and then its contract says nothing about the text.

## The mistakes

Each file in `mistakes` changes one place of the library: a zero in front of a number, the letters of a name, the order. The proof has to refuse every one of them. [The page of the programs](../README.md#adding-a-mistake) says how that works.

## Using it

```python
deps = ["//versions"],  # in the BUILD.bazel of the program
```

```rust
let old = versions::read(b"1.0.0-rc.1")?;
let new = versions::read(b"1.0.0")?;
let order = versions::compare(old, new);  // Less

let mut out = [0; 80];
let size = versions::write(old, &mut out)?;
```
