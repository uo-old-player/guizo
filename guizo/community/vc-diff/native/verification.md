# Native preview 0.1.0-preview.3 test record

December 27, 2026. The same Rust sources and test data ran directly on each machine. The programs use a single thread. The Linux speed measurements and proofs for Rattle do not apply to this translation.

| Host | Processor | Rust target | Command-line cases passed |
| --- | --- | --- | ---: |
| macOS 26.6.2 | Apple M3 | `aarch64-apple-darwin` | 7,776/7,776 |
| Windows 11 Home | Intel Core i5-12500H | `x86_64-pc-windows-msvc` | 7,776/7,776 |
| Linux | AMD Ryzen 9 8945HS | `x86_64-unknown-linux-gnu` | 7,776/7,776 |

## Desktop builds

All six unit tests and eight integration tests passed on each machine. One integration test runs the 7,776 cases. The set includes 47 fixed examples, 601 decoder cases and 7,128 one-bit changes. The test compares the program's exit code, messages and output bytes. When a patch fails, the test checks that the old destination is intact.

The other tests cover overlapping copies, references to output already written to disk, hard links, Unicode paths, file size limits, cache collisions and a retry after a small output buffer fills.

- A GNU Make 4.4 to 4.4.1 update reconstructed the 9,103,360-byte tar file exactly on both desktops. A 9,103,359-byte limit produced `OutputTooSmall` and left the previous output in place.
- Preview 2 returned a file error for large writes to the Windows null device and when using it as an empty source. Preview 3 passed both cases on Windows using `NUL`, `nul` and `\\.\NUL`. The same test on Unix checked `/dev/null` and a regular file named `NUL`.
- The Mac executable passed its ad hoc signature check and links to libSystem. The Windows build used `-C target-feature=+crt-static` and imported only Windows system libraries. Neither package needs a separate runtime download.

The [executable hashes](verified.sha256) identify the exact tested desktop programs. The packaging script checks them before creating the archives. The Rust 1.101.0 standard library notices matched on all three build machines.

## Tests after unpacking the downloads

Both computers unpacked the preview using system tools. All 21 file hashes matched on each machine. The programs ran without a development toolchain. Tests covered the README example, help and version output, paths containing spaces and Unicode, missing files, directories used as outputs, clipped patches, hard links and in-place updates. Rejections preserved existing files. No temporary output files remained.

For publication, only the wording in `README.txt` and its entry in `SHA256SUMS` changed. Both public archives contain the exact executables tested on the two machines.

- Both [threshold patches](check-paths.py) exercise all 256 instruction codes and rebuild the same 33,861 bytes. The 32,767-byte patch takes the streaming path. The 32,768-byte patch takes the in-memory path. Both returned the correct bytes, rejected a limit one byte short and rejected an invalid trailing window. xdelta3 and open-vcdiff independently checked the two valid files.
- The [large update](check-offsets.py) wrote 5,368,709,120 bytes on each machine. Its last window copied data across the 4 GiB boundary in the partially built result. A second patch read that file as its source and copied 8,206 bytes across the same boundary and through the last byte. Both hashes matched the independently generated answers. A 5,368,709,119-byte limit preserved the previous file.
- Both computers tested a 3 MiB update and a second update that reads back bytes already written to disk. The Windows tests covered the null device as source and output. The Mac tests covered standard input, named pipes and the null device.

| Verified item | SHA-256 |
| --- | --- |
| Apple silicon archive | `0b9ecb0b08e289b4f7c3e64f86e6128eb322b3bcc90a8a3cbb495137931ec3b8` |
| Windows x64 archive | `22529745d25e5f21a8c48dfb1605606a9c339838d8cd153eec63acab19012485` |
| 5 GiB result | `7f55f9226b8ac8c8842ca70b15f217bfcc2e7303be87d6e4af6f9b4774894922` |
| 8,206-byte result | `0a30f31bd17548a6a901bb9b687d5120c4a44d7edfbe8b191dc8bf89a0d88b5c` |

The Mac build has an ad hoc signature and no Apple notarization. The Windows build has no publisher signature. A browser download may trigger an operating system warning. Both builds require the correct original file. A different source with the same length can decode successfully and give the wrong bytes. Check the result against a known hash before installing it.

## Additional checks on the Linux build of the same Rust code

- The [independent checks](../oracle/run_diff.py) passed all 47 cases with xdelta3, open-vcdiff and the Rust program. Nine Python tests passed.
- Both the release and debug Rust builds passed all 7,776 cases. A clean rebuild produced an identical Linux executable.
- [6,144 generated patches](check-random.py) used all 256 instruction codes. The Rust program and the released Rattle scalar decoder each passed 12,288 checks. They matched the expected bytes at the exact limit and rejected a limit one byte too small. xdelta3 independently checked 3,779 patches. For the 2,365 patches that reused earlier output windows, open-vcdiff provided the independent check.
- The 7,776 replay patches are all smaller than 32 KiB. A [second pass](check-paths.py) inserted an empty window with a long, valid encoding of zero into the 5,621 patches with a valid header and a body. This switched the Rust program to its in-memory path without changing the expected result. Rust and Rattle both produced 794 correct outputs and 4,827 expected rejections. Patches with an invalid or incomplete header or no body were left out of this pass.
- The [public test sets](../scripts/check-public-patches.py) produced 361 passing checks across 304 distinct input and answer combinations. These include expected rejections and patches converted to the supported format. Passing does not imply support for every extension.
- A [256 MiB output](check-size.py) from a seven-byte pattern matched the expected hash. A two-window 5 GiB patch with a limit one byte too small left that file unchanged. The [large file check](../scripts/check-large.py) compared all 5,368,709,120 streamed bytes under a 1 GiB address space limit. It exercised offsets across 4 GiB and separately checked 4,096 and 4,097 windows.
- The original Linux worker test expects multiple threads to write output. This preview uses one and fails that assertion. The [portable file behavior checks](check-files.py) use the same two large inputs and passed 16 checks, including full byte comparisons, aliases, partial writes, output limits and late patch errors. File errors exit with code 3 and a diagnostic. The Linux Rattle program uses the same code with empty standard error.
- The three Linux Rattle targets rebuilt with proofs enabled. Their executable hashes matched the [published build record](../reports/rc1/builds.sha256).

## Repeat the checks

Download the [source code](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/archive/refs/tags/v0.1.0-preview.3.zip) and the [test data](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.1.0-preview.3/rattle-vcdiff-native-0.1.0-preview.3-tests.zip). Extract the test data into the source directory, leaving `threshold.zip` zipped alongside `parity.bin` and `public-tests.csv`.

With Python 3.11 or later, run the following command from that directory. Point it at the executable from the separate desktop download. Add `--full` for the 5 GiB write and readback. The smaller checks cover the switch at 32 KiB and the platform's null device. No build tools are needed for this step.

```sh
python3 native/check-desktop.py path/to/rattle-vcdiff-native
```

On Windows, use `py native\check-desktop.py path\to\rattle-vcdiff-native.exe`.

### Build and replay

Use the supplied `parity.bin` or regenerate it in the project root with the two [reference programs](../docs/build.md#verify) available.

```sh
python3 native/generate.py --check
python3 native/cases.py parity.bin
```

The replay file has SHA-256 `c5c0fd61ae5d9441e31a406627fdc2672fd19c7b9269284a22c0cc2ee5d3f4b6`. In the `native` directory set `VCDIFF_CASES` to the file's absolute path. On Windows use `$env:VCDIFF_CASES = (Resolve-Path ..\parity.bin).Path`. On a Unix shell use `export VCDIFF_CASES="$PWD/../parity.bin"`.

```sh
cargo test --release --offline --locked -j 1 -- --include-ignored --test-threads=1 --nocapture
```

Run the following from the project root. The first two commands repeat the size checks with Python 3.11 or later. Supply the appropriate executable path on Windows. The 5 GiB check needs at least 7 GiB free. Use `--work-dir` to choose another drive. The remaining checks run on Linux and use the reference programs and tested scalar binary in `build/`.

```sh
python3 native/check-size.py native/target/release/rattle-vcdiff-native
python3 native/check-offsets.py native/target/release/rattle-vcdiff-native
python3 native/check-files.py
python3 native/check-paths.py --export threshold.zip
python3 native/check-paths.py --candidate build/verified/scalar
python3 native/check-random.py
python3 native/check-random.py --seed 7413284 --cases 2048
python3 scripts/check-large.py --work-dir /tmp --gib 5 --candidate native/target/release/rattle-vcdiff-native
```

To package the exact tested programs, use Python 3.11 or later and the Rust 1.101.0 documentation installed with rustup. Supply either executable or both. A rebuild with different executable bytes requires a new verification record.

```sh
python3 native/package.py --mac path/to/rattle-vcdiff-native --windows path/to/rattle-vcdiff-native.exe
```
