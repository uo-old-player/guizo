# postcard

This library reads and writes the binary format of the Rust crate [`postcard`](https://docs.rs/postcard/1.1.1), version 1: the parts of it that [messages](../messages/README.md) needs. This project wrote it. It takes its varints from [coilproto](../coilproto/README.md), and some lemmas about them too. The files say which.

It is EXPERIMENTAL, as everything here is.

## The format

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Value. -->

- **`u8`**<br>**Bytes:** the byte · **Functions:** `read_u8`, `push_u8`
- **`bool`**<br>**Bytes:** 0 or 1, and nothing else · **Functions:** `read_bool`, `push_bool`
- **`u16`, `u32`, `u64`**<br>**Bytes:** a varint: 7 bits in each byte, the lowest first, and the top bit says that more follow. At most 3, 5 or 10 bytes, and the number has to fit the type.<br>**Functions:** `read_u16`, `push_u16` and so on
- **`i32`**<br>**Bytes:** zigzag, so that 0, -1, 1, -2 are 0, 1, 2, 3, and then a varint of 32 bits<br>**Functions:** `read_i32`, `push_i32`
- **bytes**<br>**Bytes:** their length as a varint of 64 bits, and then the bytes<br>**Functions:** `read_bytes`, `push_bytes`
- **`String`**<br>**Bytes:** the same, and the bytes have to be UTF-8<br>**Functions:** `read_text`, `push_text`
- **`Option<String>`**<br>**Bytes:** 0, or 1 and the text<br>**Functions:** `read_text_option`, `push_text_option`
- **`Vec<String>`**<br>**Bytes:** how many as a varint of 64 bits, and then each text<br>**Functions:** `read_texts`, `push_texts`

An enum is the number of its variant as a varint of 32 bits, and then its fields one after the other. A crate that has the enum writes that part: [messages](../messages/src/to_agent.rt) shows it.

Not here: signed integers of other sizes, `u128`, floats, `char`, maps, options and lists of anything but `String`, and the forms with COBS or a checksum.

## What is proved

| What | The contract |
|---|---|
| Each reader | It gives exactly what a function in [specs/Read.antt](specs/Read.antt) says for the bytes: the value and all that follows it, or `None`. |
| `read_u16`, `read_u32`, `read_u64` | They also give `Some` exactly when the bytes start with a varint of that size, as the relation in [specs/Wire.antt](specs/Wire.antt) says. |
| Each writer | It appends exactly what a function in [specs/Write.antt](specs/Write.antt) says for the value. |
| Each writer, and its reader | The reader gives the same value back from these bytes, whatever follows them. |

Every function is `#[total]`: it does not panic, and it ends. A length that lies is `None`, and no memory is reserved for it.

The reader takes a number with more bytes than it needs, as Rust's `postcard` does. The writer never makes one.

## How the specification was checked

The specification was written from what is known of the format, by a language model. No person has reviewed it yet. What speaks for it is the [comparison with the Rust crate](../messages/README.md#how-it-was-compared-with-rust), over messages that were damaged on purpose.

`src/tests.rt` has the bytes of numbers at the limits of each type, and bytes that are refused.

## The mistakes

Each file in `mistakes` changes one place of the library, and the proof has to refuse it for the reason that the file names. [Run 51492140452](https://github.com/cfigueiroa/guizo/actions/runs/51492140452) refused all six (MEASURED, [record](../../measurements/programs-run-51492140452.json)).

## Using it

```python
deps = ["//postcard"],  # in the BUILD.bazel of the program
```

```rust
let (task, rest) = postcard::read_u64(bytes)?;
let (program, rest) = postcard::read_text(rest)?;
```
