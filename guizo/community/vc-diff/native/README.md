# Native VCDIFF decoder

The native decoder combines an old file and a VCDIFF patch to make a new file. It runs directly on macOS and Windows. The 0.2 preview supports xdelta3 application headers and verifies embedded Adler-32 checksums.

[macOS, Apple silicon](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-arm64.tar.gz) · [macOS, Intel](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-x86_64.tar.gz) · [Windows x64](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-windows-x86_64.zip)

[Release notes and checksums](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0-native-preview.1) · [Native test results](../reports/native-v02/README.md) · [Previous 0.1 test record](verification.md)

## Build the 0.2 preview

Use 64-bit Rust 1.101.0 on Apple silicon, Intel Mac, Windows x64 with MSVC, or Linux x86-64. On Windows, install the C++ build tools and run `$env:RUSTFLAGS = "-C target-feature=+crt-static"` in PowerShell first to include the C runtime.

Run these commands from the repository root.

```sh
cargo build --release --locked --manifest-path native/Cargo.toml
cargo test --release --locked --manifest-path native/Cargo.toml
```

The executable is in `native/target/release/`. No separate Rust, Rattle or Linux installation is needed to run the built desktop program.

## Apply an update

```text
rattle-vcdiff-native SOURCE PATCH OUTPUT [CAPACITY_BYTES | --max-output-bytes BYTES]
```

Start with the exact original file and use a new output path. Without an explicit limit the program allows up to 64 MiB of output. For a 1 GiB limit, run the following command in the folder containing the executable and inputs.

```sh
./rattle-vcdiff-native old.bin update.vcdiff new.bin --max-output-bytes 1073741824
```

In PowerShell use `.\rattle-vcdiff-native.exe` for the program name.

To make a patch with xdelta3 for the 0.2 preview, unset the `XDELTA` environment variable and run `xdelta3 -e -D -S none -s old.bin new.bin update.vcdiff`. Add `-A -n` when preparing a patch for older 0.1 decoders.

The 0.2 preview reads version 0 with the default instruction table, optional application headers and xdelta3's per-window Adler-32 checksums. It supports overlapping copies and references to earlier output windows. It rejects custom instruction tables and secondary compression. Each encoded size and offset must fit in 32 bits. A file can exceed 4 GiB across multiple windows. See the [compatibility notes](../COMPATIBILITY.md).

Keep the inputs and their directory entries unchanged while the decoder runs. The program can read the inputs through memory mappings. Editing or truncating a mapped input during a decode can cause incorrect output or a crash. Use a stable destination in a directory under your control. Keep readers away from the output until the command succeeds.

| Exit | Meaning |
| ---: | --- |
| 0 | Decoding finished. |
| 1 | The decoder rejected the patch or the output exceeded the chosen limit. An existing output remains intact. |
| 2 | The command arguments were invalid. |
| 3 | A file operation failed. The output can be incomplete. |

Always compare the result with the publisher's expected hash before installation. A patch cut short between complete windows can decode successfully. A source file from the wrong release can produce incorrect bytes.

## How the port works

The [core generator](generate.py) checks source hashes and translates the Rattle number reader, instruction table, address cache, copy loops, checksum logic and window decoder. The [scheduler generator](schedule.py) translates the frame checks, weighted worker split, read batches and history calculations. Run both checks from the repository root with Python 3.11 or newer and rustfmt installed.

```sh
python3 native/generate.py --source-root . --check
python3 native/schedule.py --check
```

Rust uses a [bounded slice copy](src/transfer.rs) in place of the Rattle compiler's inline memory copy. Short ranges use fixed-size copies on both ends. Longer ranges copy the middle in 64-byte blocks. Tests compare the entire range and its untouched neighbors.

The Linux proofs apply to the Rattle code. The generated Rust, [hardware checksum routines](src/checksum.rs) and native file handling are tested separately. Rust uses CPU detection for AVX2 or NEON with a portable fallback. The default and 64-byte entry points can also use AVX-512 VNNI for checksums. The default still doubles repeated copies.

The [file driver](src/parallel.rs) can split independent windows across up to four workers. It maps regular inputs and sends runs of literal and source slices to the file together. Dense patches use the in-memory decoder. The [serial path](src/stream.rs) handles prior output references, aliases, devices and larger windows. Checked updates on that path keep the result private until verification. Older bytes can spill to a temporary file.

The output limit only bounds the result size. The serial path buffers the patch and any source stream without a known length. Allow room for a temporary copy of the result when overwriting inputs or using checked or dependent windows. File writes are not atomic.
