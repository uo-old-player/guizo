# coilproto

Reads and writes the wire format of [Protocol Buffers](https://protobuf.dev/programming-guides/encoding/) in [Rattle](https://github.com/anthropics/rattle), with a proof that it takes every valid message, refuses every other one, and reads back what it wrote.

```rust
let message = write_fields(&[
    Field { number: 1, value: Value::Varint(150) },
    Field { number: 2, value: Value::Bytes(b"testing") },
]);
let fields = read_fields(&message)?;   // the same two fields, and the text isn't copied
let Some(Value::Varint(count)) = last(&fields, 1) else { return None };   // 150
```

> [!WARNING]
> **Rattle proves every contract here, but Rattle itself is an unaudited research preview with known holes.** Its front end is trusted and not verified, and these specifications have had no independent review.

It works on fields with numbers, and doesn't read `.proto` files or make structs from them. So it fits where a few messages are known, or where a program has to look into any message.

| Function | Promises |
|---|---|
| `read_fields(bytes)` | Gives the fields of the message in their order, and `None` only if the bytes aren't a message |
| `write_fields(fields)` | Gives a message with exactly these fields, and lengths and numbers in the fewest bytes. The fields' numbers have to be from 1 to 536870911, and the caller proves that |
| `read_field(bytes)`, `push_field(output, field)` | Do the same for one field, so that a message needs no list |
| `last(fields, number)` | Gives the value of the last field with this number. Parsers have to take that one for a number, a string or bytes. For a message they have to merge all of them, as if their bytes were one message |
| `read_varints`, `read_fixed32s`, `read_fixed64s` | Give all numbers of a packed list, and `None` only if it isn't one. Those with `push` write it |
| `read_varint`, `push_varint` | Read and write one number. It is written in the fewest bytes |
| `fold`, `unfold` | Change between an integer and the number that `sint32` and `sint64` write for it. For `int32` and `int64` that is `integer.cast_unsigned()` |

[`Wire.antt`](coilproto/specs/Wire.antt) says what a message is, with varints in [`Varints.antt`](coilproto/specs/Varints.antt). Bytes have at most one reading, which `message-unique` in [`Fields.antt`](coilproto/proofs/Fields.antt) proves. So what `read_fields` gives for a written message are the fields that went in.

No function panics, and all end, for all bytes. Like most parsers it takes a varint that is longer than it has to be, up to 10 bytes, and refuses one beyond a `u64`. A text comes as bytes, and `str::from_utf8` checks it.

The format asks for messages of [less than 2 GiB](https://protobuf.dev/programming-guides/encoding/#size-limit). Nothing here checks that, and other programs may refuse longer ones.

## To do

- [x] Prove that bytes have at most one reading ([`Fields`](coilproto/proofs/Fields.antt))
- [x] Prove that a varint is written in the fewest bytes ([`VarintLaws`](coilproto/proofs/VarintLaws.antt))
- [x] Plant the bugs of [`bugs.py`](tests/bugs.py), and require that the proofs refuse each ([`refused.py`](tests/refused.py))
- [ ] Read groups, which `proto2` had and which are refused so far
- [ ] Make structs and their code from `.proto` files
- [ ] Read the JSON form of messages

## Checks

`ci/verify.sh` runs the first four. GitHub [runs all five](.github/workflows/ci.yml) where its machine has enough memory for Rattle, and [`prove_locally.sh`](ci/prove_locally.sh) does on your own, and can show the result at the commit. [`logic.py`](tests/logic.py) needs no Rattle: it takes the contracts out, tests what is left as ordinary Rust, and plants bugs that the tests have to find.

1. [`check_policy.py`](ci/check_policy.py) refuses build files that skip proofs, assume axioms or call foreign code, and proofs that nothing checks.
2. `bazel build //...` checks the proofs.
3. `bazel test //...` runs the unit tests.
4. [`differential.py`](tests/differential.py) compares the executable with a separate reader and writer in Python, for all short messages of selected bytes, and for random messages that are damaged in places. The proofs don't replace this, since Rattle's front end is trusted and not verified.
5. [`refused.py`](tests/refused.py) plants bugs in the source, and fails unless the proofs refuse each. `prove_locally.sh` and GitHub run it after the others, in their own copy, since it changes files.

## Using it

Rattle itself has no package registry. Copy the folder `coilproto/` to your own Bazel workspace, and add `//coilproto` to the `deps` of your crate. The build then checks the proofs on your side too.

## Building

You need x86-64 Linux with AVX2 and 16 GiB of memory.

```sh
ci/install_toolchain.sh ~/rattle   # gets Rattle, its compiler and Bazel, and writes user.bazelrc
ci/verify.sh
```

Rattle has no releases yet, so the compiler is [our build](https://github.com/iluebbe/coilback/releases/tag/toolchain-3237c14) of the commit in [`toolchain/pin.env`](toolchain/pin.env), which also has its hash. To trust nobody, [bootstrap it](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) yourself, in hours and with 32 GiB of memory, put it in `~/rattle/rattle/build/rattle`, and write its hash there.

## License

[Apache License 2.0](LICENSE), the same as Rattle. [`NOTICE`](NOTICE) says whose work this is. This project isn't by Anthropic.
