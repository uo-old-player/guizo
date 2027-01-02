# Crates from crates.io

`from-cargo` takes a project of Cargo and makes a package that the compiler of Guizo builds: the project, and everything that it depends on. The derives work, `#[derive(Serialize, Deserialize)]` among them.

**Nothing here is proved, and most crates do not build yet.** The compiler reads a dialect that is smaller than Rust. The folder [`ported`](ported) has a patch for each crate that needed one, and a crate that nobody tried will probably need one too.

## Use it

You need Cargo, Python 3.11 or later, `patch`, and [the toolchain](../toolchain/README.md), v0.1.0-alpha.7 or later. In the folder of your project:

```sh
git clone --depth 1 https://github.com/guizo-project/guizo ~/guizo-checkout
~/guizo-checkout/guizo/crates/from-cargo
cd target/guizo
~/guizo-checkout/guizo/cargo/cargo-guizo run
```

`cargo-guizo test` runs the tests of your project there, and not those of its dependencies, as Cargo does.

If `from-cargo` says that a crate goes without a patch and there is one for another version, the `cargo update` that it prints takes that version.

## What was tried

[`tests/compare.py`](tests/compare.py) builds 40 small projects with Cargo and with Guizo and compares what the two programs print. In a run of [the workflow `crates`](../../.github/workflows/crates.yml) they have to print the same bytes.

<!-- A list, because a table of these cells is wider than the page. -->

- [**`text`**](tests/text/src/main.rs)<br>`serde_json`, `anyhow`, `regex`, `fastrand`, `shlex` and `once_cell`, and two tests of its own
- [**`derives`**](tests/derives/src/main.rs)<br>`serde` and `thiserror` with their derives: renamed and left out fields, tagged enums, unknown fields refused
- [**`macros`**](tests/macros/src/main.rs)<br>`async-trait`, `strum` and `bytemuck` with their macros, `rustversion`, `pastey`
- [**`handmade`**](tests/handmade/src/main.rs)<br>Two crates of macros that the project has of its own, with derives, attributes and macros called by name. One uses `syn` and `quote`, and one uses nothing
- [**`collections`**](tests/collections/src/main.rs)<br>`smallvec`, `indexmap`, `flate2`, `slab` and `fixedbitset`
- [**`tables`**](tests/tables/src/main.rs)<br>`hashbrown` in three versions at once, `indexmap` and `lru`
- [**`encodings`**](tests/encodings/src/main.rs)<br>`base64` in two versions, `itoa`, `ryu` and `serde_ignored`
- [**`hashes`**](tests/hashes/src/main.rs)<br>`sha1` and `sha2` in two versions each, `hmac`, `crc32fast` and `adler2`. Nobody has reviewed how these behave with secrets
- [**`system`**](tests/system/src/main.rs)<br>`libc`, `memmap2`, and `getrandom` in two versions
- [**`labels`**](tests/labels/src/main.rs)<br>`displaydoc` and `zerofrom` with their derives
- [**`tasks`**](tests/tasks/src/main.rs)<br>`tokio`: tasks on one thread and on several, channels, timers, `select!` and files
- [**`parallel`**](tests/parallel/src/main.rs)<br>`rayon`
- [**`commands`**](tests/commands/src/main.rs)<br>`clap` with its derive
- [**`dates`**](tests/dates/src/main.rs)<br>`chrono`
- [**`names`**](tests/names/src/main.rs)<br>`semver`, `uuid`, `fancy-regex`, `log` and `rand`
- [**`bridge`**](tests/bridge/src/main.rs)<br>`rusqlite`, with SQLite, in a crate [that stays in Rust](#a-crate-that-stays-in-rust)
- [**`blocks`**](tests/blocks/src/main.rs)<br>`zstd`, through [a stand-in](#a-stand-in-for-a-crate)
- [**`ureq2`**](tests/ureq2/src/main.rs)<br>`ureq` 2, with a server on this machine
- [**`ureq3`**](tests/ureq3/src/main.rs)<br>`ureq` 3, with a server on this machine
- [**`addresses`**](tests/addresses/src/main.rs)<br>`socket2`: options, addresses and two sockets that talk on this machine
- [**`database`**](tests/database/src/main.rs)<br>`rusqlite`, with nothing in the project marked
- [**`ciphers`**](tests/ciphers/src/main.rs)<br>`ring`
- [**`swap`**](tests/swap/src/main.rs)<br>`self-replace`
- [**`locales`**](tests/locales/src/main.rs)<br>`sys-locale`
- [**`settings`**](tests/settings/src/main.rs) and [**`ordered`**](tests/ordered/src/main.rs)<br>`toml`, read, written and refused, with and without `preserve_order`
- [**`archive`**](tests/archive/src/main.rs)<br>`tar` and `filetime`
- [**`signatures`**](tests/signatures/src/main.rs)<br>`minisign-verify`
- [**`flags`**](tests/flags/src/main.rs)<br>`bitflags`
- [**`handlers`**](tests/handlers/src/main.rs)<br>`signal-hook-registry`
- [**`images`**](tests/images/src/main.rs)<br>`png`, with `fdeflate` and `simd-adler32`
- [**`numbers`**](tests/numbers/src/main.rs)<br>`errno`
- [**`samples`**](tests/samples/src/main.rs)<br>`sobol_burley`
- [**`words`**](tests/words/src/main.rs)<br>`fcntl`, `ioctl`, `open` and `syscall` of `libc`, and the number of the last error
- [**`cells`**](tests/cells/src/main.rs)<br>`filetime` 0.2.29, `once_cell` as a static and a field, and the groups of a match of `regex` with `[]`
- [**`scratch`**](tests/scratch/src/main.rs)<br>`tempfile`, through a stand-in
- [**`signals`**](tests/signals/src/main.rs)<br>`ctrlc`, through a stand-in, and `wait-timeout`
- [**`shapes`**](tests/shapes/src/main.rs)<br>No crate: functions and types of the project that take a `dyn`, text or a slice through a `?Sized` parameter
- [**`failures`**](tests/failures/src/main.rs)<br>No crate: the error inside an `io::Error`, `CommandExt`, `type_name` of a type parameter, the ends of a pipe given to a program, and what the edition of 2021 says of `env::set_var` and of a returned `impl Trait`
- [**`folders`**](tests/folders/src/main.rs)<br>No crate: a member that takes a module, text and bytes from outside its folder

## A crate that stays in Rust

Some crates will not build here soon: `wgpu`, `winit`, `ring`, `rusqlite`, and others that are large or have C or assembly below them. Put what you use of them in a crate of your project, and mark that crate in its `Cargo.toml`:

```toml
[package.metadata.guizo]
built-by = "rustc"
```

`rustc` then builds that crate, with all that is below it, and Guizo builds the others. **The source is the same for Cargo, which reads nothing of this mark.** `from-cargo` reads what the `lib.rs` of the crate offers, and writes a crate of the same name that calls it, with [`across.py`](across.py).

- **Goes over as it is**<br>Numbers, `bool`, `&str`, and slices of numbers
- **Goes over as a copy, in bytes**<br>`String`, `char`, `PathBuf`, `Duration`, `Vec`, `BTreeMap`, `Option`, `Result`, `Box`, tuples, arrays, and each `struct` or `enum` whose fields are all public and of these types
- **Stays on its side**<br>A `struct` with a private field. The program can own it, borrow it, call its methods, and get it in an `Option` or a `Result`
- **Left out, with a message**<br>Functions that are generic, `async` or `unsafe`, closures, trait objects, a `&mut` to what goes over as a copy, `&str` as a result, and what is in a module of the crate

A type that stays is not `Send` or `Sync` for the program. If it is one in Rust, say so with `send = ["Name"]` or `sync = ["Name"]` below `built-by`. `rustc` refuses it if that is not true. Traits don't go over, but for the derives of the standard library.

A panic on the Rust side ends the program. [Decision 0017](../docs/DECISIONS/0017-libraries-in-rust.md) says why this is there, and [a window](../examples/window/README.md) shows the same thing with the calls written by hand.

## A stand-in for a crate

A crate that many projects use doesn't have to be wrapped by each of them. The folder [`standins`](standins) has crates that take the place of one from crates.io. `NAME-VERSION/src` has the names of that crate, in the dialect, and `NAME-VERSION/rustc` is a crate that stays in Rust and uses the real one. `from-cargo` puts it in by itself, **and your project changes nothing**.

- [**`zstd` 0.13**](standins/zstd-0.13/src/lib.rs)<br>`bulk::compress` and `decompress`, `encode_all`, `decode_all`, `copy_encode` and `copy_decode`. Not `Encoder`, `Decoder` or `zstd_safe`
- [**`ureq` 2**](standins/ureq-2/src/lib.rs) and [**`ureq` 3**](standins/ureq-3/src/lib.rs)<br>Requests, headers, JSON, agents and timeouts. A body is in memory as a whole. Not cookies, middleware, a proxy or TLS settings of your own
- [**`rusqlite` 0.41**](standins/rusqlite-0.41/src/lib.rs)<br>Connections, statements, transactions and values. `query` reads every row before it gives the first. Not named parameters, savepoints, blobs, hooks or backups
- [**`ring` 0.17**](standins/ring-0.17/src/lib.rs)<br>RSA and new keys take their random numbers from the system, and not from the `rng` that you give. Not `agreement`, `hkdf`, `pbkdf2` or signing with ECDSA, so `rustls` does not build on it
- [**`tempfile` 3**](standins/tempfile-3/src/lib.rs)<br>Files and folders with the names of the real crate. A `TempPath` gives a `PathBuf` with `*`, and not a `Path`
- [**`ctrlc` 3**](standins/ctrlc-3/src/lib.rs)<br>Not `Signal` and `SignalType`
- [**`self-replace` 1**](standins/self-replace-1/src/lib.rs) and [**`sys-locale` 0.3**](standins/sys-locale-0.3/src/lib.rs)
- [**`toml` 0.8**](standins/toml-0.8/src/lib.rs)<br>Read, written and changed, with the messages of the crate and dates. Not the types `Serializer` and `ValueSerializer`

A stand-in has the part of its crate that somebody needed. What it leaves out gives an error that the name was not found. A patch for the version that you have comes before a stand-in.

## How it works

1. Cargo resolves the versions and the features and runs the build scripts, as in any build. So **the code of your dependencies runs on your machine**, here as with Cargo.
2. The sources are copied to `target/guizo`, and each crate gets its patch.
3. A crate of macros is an ordinary library that turns tokens into tokens. `from-cargo` builds those of your project into one program, with [`expand`](expand/src/main.rs), and Guizo compiles that program.
4. The program reads the copies and writes in them what each macro gives. The compiler then sees plain code and runs nobody's code. You can read what it saw in `target/guizo/crates`.

[Decision 0016](../docs/DECISIONS/0016-macros-before-the-compiler.md) says why it is done so.

## What does not work

- `libc` has no unions and no statics, and only the names of Linux with glibc. Of its functions with a variable number of arguments it has `open`, `openat`, `fcntl`, `ioctl`, `syscall`, `prctl`, `ptrace` and `mremap`, called by their names. It has no `printf`.
- `sha1` and `sha2` run without the instructions that the processor has for them, and a state of 0.11 can't be saved.
- `tokio` has no `task_local!` and no owned guards of its locks, and `select!` takes eight branches. Its network, processes and signals were not tried.
- `rayon` has no parallel strings, no sorting by a cached key, no `intersperse` and no `par_chunk_by`, and `crossbeam-utils` has no `AtomicCell`.
- `pin-project-lite` does not refuse a type of yours that has a `Drop` of its own, which Cargo does. Build with Cargo too.
- A type parameter can't be `str`, a slice or a `dyn`. In the crates of your project, `from-cargo` writes `&dyn Trait` for a `&T` with `T: Trait + ?Sized` when the project has that `dyn` and the function names `T` nowhere else. Text and slices do go to a `&T` with `T: ?Sized + Trait`, if the function only borrows it, and if the trait has an `impl<T: ?Sized + Trait> Trait for &T`, as those of `serde` do, or one impl for all types that asks for nothing but traits of the library. An own trait with an `impl Trait for str` is not enough, and neither is a trait with an associated type. `&OsStr` and `&Path` don't go to such a parameter.
- `IndexMap` finds a key by a `&str` or a slice when the key is a `String`, a `Vec`, or a `Box`, `Rc`, `Arc` or `Cow` of text. A `Borrow` impl of your own is not asked.
- A patch can leave out what the compiler has no way to say. That of `indexmap` has no slices of a map, for one. A program that uses such a part does not build.
- The processor's vector instructions have no name here, so `memchr` and the crates above it run their plain code, which is slower.
- `tar` does not take an `Archive<dyn Read>`. Its `xattr` was not tried.
- `regex` keeps the text of each group that a program reads with `[]` until the `Captures` ends.
- `anyhow` keeps the memory of each error until the program ends.
- `type_name::<T>()` of a function's own `T` needs `T: Any`. In the crates of your project `from-cargo` adds that bound, and nothing adds it to a generic function that calls the first one. The text can differ from Rust's, as it can between two versions of Rust.
- A closure's parameter `Box<dyn Trait>` can't borrow. In the crates of your project `from-cargo` writes `Box<dyn Trait + 'static>` for it, since the compiler would refuse to give the box to a thread.
- A procedural macro that stands in the text of a `macro_rules!`, as `paste!` often does, is not run: the compiler refuses the call. The same holds for a derive that stands there. The patches of `kira` and `font-types` write out what those gave.
- `serde_json` has no `RawValue`, `const-oid` has no `ObjectIdentifierRef`, and `zerocopy` has no impls for the types of vector instructions. `bytemuck` casts no `Box`, `Rc` or `Arc` of a slice.
- Only Linux on x86-64.

## Whose code this is

The patches are parts of the crates that they change, and each has the licence of its crate. The first line of a patch names the crate, its licence and where it comes from, and the folder [`ported/licenses`](ported/licenses) has the texts. For those under MIT or Apache-2.0 the text of Apache-2.0 is [the one of this repository](../../LICENSE). The projects themselves are not in this repository, and their authors have nothing to do with it. Please bring what fails here to us, and not to them.
