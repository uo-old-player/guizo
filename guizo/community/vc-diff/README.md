# Rattle VCDIFF

Rattle VCDIFF rebuilds a file from an older copy and a [VCDIFF](https://www.rfc-editor.org/rfc/rfc3284.html) patch. The Linux decoder is written in [Rattle](https://github.com/anthropics/rattle). All three decoder cores have machine-checked proofs that they match the same [reference decoder](#what-the-proofs-cover).

The default Linux program rebuilt a **469 MB Go archive in under 200 ms** from a 45 MB patch and the previous version. On a Ryzen 9 8945HS, it had the lowest median time on [all 20 Linux benchmarks against 31 rival configurations](reports/v02/release/README.md#all-31-rival-configurations).

| Download | Version | SHA-256 |
| --- | --- | --- |
| [Linux x86-64](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0/rattle-vc-diff-0.2.0-linux-x86_64.tar.gz) | 0.2.0 | [Checksum](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0/rattle-vc-diff-0.2.0-linux-x86_64.tar.gz.sha256) |
| [macOS, Apple silicon](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-arm64.tar.gz) | [0.2.0 preview 1](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0-native-preview.1) | [Checksum](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-arm64.tar.gz.sha256) |
| [macOS, Intel](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-x86_64.tar.gz) | [0.2.0 preview 1](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0-native-preview.1) | [Checksum](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-macos-x86_64.tar.gz.sha256) |
| [Windows x64](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-windows-x86_64.zip) | [0.2.0 preview 1](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0-native-preview.1) | [Checksum](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-0.2.0-preview.1-windows-x86_64.zip.sha256) |

[Watch the demo](https://drive.google.com/file/d/1yi-Yhc2hbRJqugqiClmOQr6KiQ7Vp9l8/view?usp=sharing) · [Download the MP4](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-demo.mp4) · [Captions](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/download/v0.2.0-native-preview.1/rattle-vcdiff-native-demo.vtt)

[![Watch Rattle VCDIFF apply a software update](docs/demo.webp)](https://drive.google.com/file/d/1yi-Yhc2hbRJqugqiClmOQr6KiQ7Vp9l8/view?usp=sharing)

## Quick start

### Linux

Download the archive and checksum for Linux above. The standalone executable needs an x86-64-v3 CPU with AVX2. It runs without Rattle or Bazel.

```sh
sha256sum -c rattle-vc-diff-0.2.0-linux-x86_64.tar.gz.sha256
tar -xzf rattle-vc-diff-0.2.0-linux-x86_64.tar.gz
cd rattle-vc-diff-0.2.0-linux-x86_64
bin/rattle-vcdiff example/old.txt example/change.vcdiff hello.txt
cat hello.txt
# Hello, world!
```

**Use `bin/rattle-vcdiff` by default.** It already uses AVX2 to verify checksums. Its copy strategy, called `scalar` in the tests, had the highest median throughput on both plain and checksummed patches in the [in-memory comparison](reports/v02/release/README.md#which-binary-to-use). The archive includes two alternatives for testing on other workloads.

To apply an update, give the command the exact old file, the patch and a new output path. The default output limit is 64 MiB. This example allows 1 GiB. A final byte count without the option name still works.

```sh
bin/rattle-vcdiff app-v1.bin update.vcdiff app-v2.bin --max-output-bytes 1073741824
```

Version 0.2 reads xdelta3 application headers and verifies each window checksum present. A mismatch returns `ChecksumMismatch`. Check the completed file against the publisher's hash too. A patch cut short [between two windows](docs/verification.md#final-010-package-checks) can still produce a valid shorter file.

[Release notes](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0) · [Build from source](docs/build.md) · [Command reference](docs/release.md)

### macOS and Windows

The [native previews](https://github.com/Muhammad-B-Sayed/rattle-vc-diff/releases/tag/v0.2.0-native-preview.1) run directly on Apple silicon, Intel Macs and Windows x64. No Linux environment or Rust installation is needed. The 0.2 port reads application headers, verifies Adler-32 checksums and can decode independent windows in parallel.

**What the proofs cover.** Rattle and AnTT prove that the three Linux x86-64 decoder cores match the reference. The desktop programs use a 1:1 Rust translation of the core algorithms with separate file handling. The Rust builds are tested and carry no formal proof.

Unpack the archive and open a terminal in the extracted folder. Apple has not notarized these Mac builds. The Windows executable has no publisher signature.

On macOS, run this example in Terminal.

```sh
./rattle-vcdiff-native example/old.txt example/change.vcdiff hello.txt
```

On Windows, run it in PowerShell.

```powershell
.\rattle-vcdiff-native.exe example\old.txt example\change.vcdiff hello.txt
```

Open `hello.txt` to see `Hello, world!`. To apply another patch, replace the three paths with the original file, the patch and a new output file. See the [native guide](native/README.md) for size limits and examples.

### Create a compatible patch with xdelta3

With the `XDELTA` environment variable unset, use [xdelta3](https://github.com/jmacd/xdelta) to make a patch for all four 0.2 downloads.

```sh
xdelta3 -e -D -S none -s app-v1.bin app-v2.bin update.vcdiff
```

For compatibility with older 0.1 decoders, omit metadata and checksums too.

```sh
xdelta3 -e -D -S none -A -n -s app-v1.bin app-v2.bin update.vcdiff
```

Keep `-S none`. The decoder supports the default code table and uncompressed sections. Secondary compression such as DJW, FGK and LZMA is unsupported. Each encoded integer, including the starting offset of a source segment, must fit in 32 bits. The largest offset is 4,294,967,295 bytes. Multiple windows can produce files larger than 4 GiB. [Compatibility and limits](COMPATIBILITY.md)

## Performance

The [demo](reports/v02/release/README.md#the-demo) shows Go 1.19.2 updating to 1.19.3 in 182 ms. Repeating that test after unpacking the release took 190 ms with Rattle VCDIFF, 273 ms with Lotlab rxdelta, 401 ms with xdelta3 and 1,269 ms with Google Open-VCDIFF. All four produced identical files. These are medians of five runs per program.

For the four rivals shown in the video, each program ran 20 times per patch. The numbers below compare the time to start the command, read the inputs, apply the patch and write the file. They exclude download time and the rest of installation.

| Compared with | Speed in the demo run | Speed in the release rerun | Patches won in each run |
| --- | ---: | ---: | ---: |
| [xdelta3](https://github.com/jmacd/xdelta) | 2.98× | 2.94× | 20/20 |
| [Google Open-VCDIFF](https://github.com/google/open-vcdiff) | 5.47× | 5.41× | 20/20 |
| [xdelta-rs](https://crates.io/crates/xdelta-rs) | 2.79× | 2.78× | 20/20 |
| [Lotlab rxdelta](https://github.com/Lotlab/rxdelta3) | 1.75× | 1.74× | 20/20 |

These Linux tests used a Ryzen 9 8945HS, cached inputs and memory-backed output. Each ratio is the geometric mean of the 20 per-patch median time ratios. The [demo measurements](reports/v02/release/demo/twenty-medians.csv) and the [repeat using the unpacked release](reports/v02/release/replay/twenty-medians.csv) are separate runs.
The [full 0.2.0 comparison](reports/v02/release/README.md#all-31-rival-configurations) includes 31 rival configurations. Some projects have more than one version or mode. Thirty produced the correct output on all 20 patches. One qualified on nine. Only correct results counted. [Closest rival on each patch](reports/v02/release/field/closest.csv)

### What changed since 0.1

Across [eight software updates](reports/v02/r4/README.md#eight-software-updates-on-amd), version 0.2 averaged **15% higher speed** with normal memory settings and **52% higher speed** with transparent huge pages disabled. These tests allowed three logical CPUs on the same AMD machine. Six of eight updates improved with normal settings. Curl and FFmpeg were slightly slower. Linux 5 fell from 1,332 ms to 788 ms and peak memory fell from 1,300 MiB to 180 MiB.

The [larger comparison](reports/v02/r4/README.md#same-machine-comparisons) includes results that went the other way. With one CPU and large pages off, Lotlab won seven of 28 AMD tests. On an Intel Core i5-12500H running Linux under WSL2, the two Rattle releases were effectively tied with three CPUs and normal settings. That machine ran the 20 smaller patches. Available memory ruled out the eight large updates.

[Release measurements and reruns](reports/v02/release/README.md) · [CPU time, memory and disk tests](reports/v02/r4/README.md) · [How to reproduce the benchmarks](benchmarks/matrix/README.md)

## What the proofs cover

A VCDIFF instruction can copy bytes that the decoder has just written. Suppose the output starts with `ab` and the next instruction says to copy six bytes from the beginning. Copying the first `ab` makes another pair available to copy. The result is `abababab`.

The [reference decoder](format/src/lib.rt) describes this one byte at a time. The [optimized code](bulk/src/lib.rt) can double a whole block in one step. Rattle's proof checker verifies that the scalar, AVX2 and AVX-512 cores produce the same bytes or report the same error as the reference for every input within the [documented limits](PROOF_SCOPE.md).

The file tool can skip unused parts of the old file and process up to four independent sections at once. Separate tests cover file handling and parallel execution. [Independent tests](oracle/run_diff.py) help catch mistakes in the reference itself. The project has no independent production audit.

## Verification

The [native test report](reports/native-v02/README.md) covers one million generated window trials, 98,400 checks against the independent reference, Miri, AddressSanitizer and ThreadSanitizer. Those comparisons include 65,536 [mutation fuzz tests](native/check-parity.py) that insert, remove, truncate or flip patch data. On Apple silicon, Intel Mac and Windows x64, the tests also rebuilt a 5 GiB file and checked reads across the 4 GiB boundary. [Compare the native builds](reports/native-v02/README.md#file-updates) or [check the executable hashes](native/verified.sha256).

The [three Linux executables](reports/v02/r4/builds.sha256) passed 98,304 randomized checks and each rebuilt a 65 GiB file byte for byte. The [unpacked 0.2.0 archive](reports/v02/release/README.md#release-checks) passed 28,500 additional checks.

Run these commands from the repository root to check the recorded results and the two patch profiles.

```sh
python3 -B reports/v02/recheck.py
python3 -B benchmarks/check-report.py
python3 -B oracle/run_diff.py --selftest --profile v02
python3 -B oracle/run_diff.py --selftest
```

[Verification notes](docs/verification.md) · [Format rules](SPEC.md) · [Public test sets](reports/public/README.md)

## License

[Apache License 2.0](LICENSE). Each archive includes the applicable [Linux](NOTICE) or [native](native/NOTICE) notice and third-party licenses.
