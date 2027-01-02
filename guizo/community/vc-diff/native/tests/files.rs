//! Exercise the actual executable with native paths and files.
#![forbid(unsafe_code)]

use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const TOOL: &str = env!("CARGO_BIN_EXE_rattle-vcdiff-native");
const KEEP: &[u8] = b"existing contents\0";
const GOOD: &[u8] = b"\xd6\xc3\xc4\0\0\x01\x07\0\x0f\x0e\0\x07\x02\x01world!\n\x17\x08\0";

struct Scratch(PathBuf);
impl Scratch {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("vcdiff-{label}-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn run(
    source: &Path,
    patch: &Path,
    out: &Path,
    cap: u64,
    error: &[u8],
    expected: &[u8],
    name: &str,
) {
    let mut cmd = Command::new(TOOL);
    cmd.arg(source).arg(patch).arg(out);
    if cap != u64::MAX {
        cmd.arg(cap.to_string());
    }
    let got = cmd.output().unwrap();
    assert_eq!(
        got.status.code(),
        Some(i32::from(!error.is_empty())),
        "{name}: {:?}",
        got.stderr
    );
    assert!(got.stdout.is_empty(), "{name}");
    assert_eq!(got.stderr, error, "{name}");
    assert!(
        fs::read(out).unwrap() == expected,
        "{name}: output bytes changed"
    );
}

#[test]
fn aliases_and_limits() {
    let temp = Scratch::new("paths");
    let source = temp.0.join("old file Δ.bin");
    let patch = temp.0.join("改.vcdiff");
    let link = temp.0.join("linked file");
    fs::write(&source, b"Hello, ").unwrap();
    fs::write(&patch, GOOD).unwrap();
    fs::hard_link(&source, &link).unwrap();
    run(
        &source,
        &patch,
        &link,
        13,
        b"ERR:OutputTooSmall\n",
        b"Hello, ",
        "short",
    );
    run(
        &source,
        &patch,
        &link,
        14,
        b"",
        b"Hello, world!\n",
        "linked",
    );
    fs::write(&source, b"Hello, ").unwrap();
    run(
        &source,
        &patch,
        &patch,
        14,
        b"",
        b"Hello, world!\n",
        "patch alias",
    );
    fs::write(&patch, GOOD).unwrap();
    run(
        &source,
        &patch,
        &source,
        14,
        b"",
        b"Hello, world!\n",
        "in-place",
    );
    assert_eq!(Command::new(TOOL).output().unwrap().status.code(), Some(2));
    assert_eq!(
        Command::new(TOOL)
            .arg(temp.0.join("missing"))
            .arg(&patch)
            .arg(&source)
            .output()
            .unwrap()
            .status
            .code(),
        Some(3)
    );
    assert_eq!(fs::read(&source).unwrap(), b"Hello, world!\n");
}

#[test]
fn selected_source_range() {
    let temp = Scratch::new("range");
    let src = temp.0.join("source");
    let patch = temp.0.join("change");
    let out = temp.0.join("out");
    let mut f = File::create(&src).unwrap();
    f.seek(SeekFrom::Start(1 << 26)).unwrap();
    f.write_all(b"Hello, ").unwrap();
    drop(f);
    let mut input = GOOD.to_vec();
    input.splice(7..8, [0xa0, 0x80, 0x80, 0]);
    fs::write(&patch, input).unwrap();
    run(
        &src,
        &patch,
        &out,
        14,
        b"",
        b"Hello, world!\n",
        "64 MiB offset",
    );
}

fn next<const N: usize>(reader: &mut impl Read) -> [u8; N] {
    let mut data = [0; N];
    reader.read_exact(&mut data).unwrap();
    data
}
fn field(reader: &mut impl Read) -> Vec<u8> {
    let size = u32::from_le_bytes(next(reader)) as usize;
    assert!(size < 4 * 1024 * 1024);
    let mut data = vec![0; size];
    reader.read_exact(&mut data).unwrap();
    data
}

#[test]
#[ignore = "generate the replay file with native/cases.py and set VCDIFF_CASES"]
fn replay() {
    let temp = Scratch::new("replay");
    let src = temp.0.join("old.bin");
    let patch = temp.0.join("update.vcdiff");
    let out = temp.0.join("new.bin");
    let path = std::env::var_os("VCDIFF_CASES").expect("set VCDIFF_CASES");
    let mut r = BufReader::new(File::open(path).unwrap());
    assert_eq!(&next::<4>(&mut r), b"RV02");
    for _ in 0..12445 {
        let cap = u64::from_le_bytes(next(&mut r));
        let name = String::from_utf8(field(&mut r)).unwrap();
        fs::write(&src, field(&mut r)).unwrap();
        fs::write(&patch, field(&mut r)).unwrap();
        let error = field(&mut r);
        let output = field(&mut r);
        fs::write(&out, KEEP).unwrap();
        run(
            &src,
            &patch,
            &out,
            cap,
            &error,
            if error.is_empty() { &output } else { KEEP },
            &name,
        );
    }
    assert_eq!(r.read(&mut [0u8]).unwrap(), 0);
    println!("Passed 72 fixtures, 885 decoder checks and 11488 bit changes");
}

const HEADER: &[u8] = b"\xd6\xc3\xc4\0\0";
const MIB: usize = 1 << 20;

fn var(n: usize) -> Vec<u8> {
    let mut bytes = vec![(n & 127) as u8];
    let mut left = n >> 7;
    while left > 0 {
        bytes.push(128 | (left & 127) as u8);
        left >>= 7;
    }
    bytes.reverse();
    bytes
}

fn window(
    segment: (u8, usize, usize),
    length: usize,
    data: &[u8],
    codes: &[u8],
    addresses: &[u8],
) -> Vec<u8> {
    let (flag, size, pos) = segment;
    let mut out = vec![flag];
    if flag != 0 {
        out.extend(var(size));
        out.extend(var(pos));
    }
    let mut body = var(length);
    body.push(0);
    for bytes in [data, codes, addresses] {
        body.extend(var(bytes.len()));
    }
    for bytes in [data, codes, addresses] {
        body.extend(bytes);
    }
    out.extend(var(body.len()));
    out.extend(body);
    out
}

#[test]
fn flushed_history_and_prior_target() {
    let temp = Scratch::new("history");
    let src = temp.0.join("old");
    let patch = temp.0.join("delta");
    let out = temp.0.join("out");
    // The first COPY starts two bytes before the flush. The second COPY
    // reads the preceding window, first from disk and then from RAM.
    let split = 8 * MIB;
    let size = split + 7;
    let mut codes = vec![0];
    codes.extend(var(split - 2));
    codes.extend([10, 19]); // ADD 9 and COPY with an explicit length
    codes.extend(var(27));
    let mut p = HEADER.to_vec();
    p.extend(window(
        (0, 0, 0),
        size + 27,
        b"!abcdefghi",
        &codes,
        &var(split - 2),
    ));
    p.extend(window(
        (2, 31, split - 2),
        35,
        b"?",
        &[2, 19, 31, 19, 3],
        &[0, 0],
    ));
    let mut answer = vec![b'!'; split - 2];
    answer.extend(b"abcdefghi".repeat(4));
    answer.push(b'?');
    answer.extend(b"abcdefghi".repeat(3));
    answer.extend(b"abcdabc");
    fs::write(&src, b"").unwrap();
    fs::write(&patch, &p).unwrap();
    for mode in ["new", "existing"] {
        run(&src, &patch, &out, answer.len() as u64, b"", &answer, mode);
    }
    // A trailing bad window must not leave any early bytes on disk.
    p.push(3);
    fs::write(&patch, &p).unwrap();
    fs::write(&out, KEEP).unwrap();
    run(
        &src,
        &patch,
        &out,
        u64::MAX,
        b"ERR:InvalidWindowBounds\n",
        KEEP,
        "late error",
    );
    fs::remove_file(&out).unwrap();
    let got = Command::new(TOOL)
        .arg(&src)
        .arg(&patch)
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(got.status.code(), Some(1));
    assert!(!out.exists());
}

#[test]
fn streaming_aliases_and_rotating_seed() {
    let temp = Scratch::new("aliases");
    let src = temp.0.join("source.bin");
    let patch = temp.0.join("patch");
    let out = temp.0.join("result");
    let n = 3 * MIB + 31;
    let mut p = HEADER.to_vec();
    let mut codes = vec![8, 19]; // Seven-byte literal seed
    codes.extend(var(n - 7));
    codes.push(20); // The source read comes after a flush.
    p.extend(window((1, 4, 1), n + 4, b"1234567", &codes, &[4, 0]));
    let mut expected = b"1234567".repeat(n / 7 + 1);
    expected.truncate(n);
    expected.extend(b"TAIL");
    for mode in ["same", "link", "case", "patch"] {
        fs::write(&src, b"zTAIL").unwrap();
        fs::write(&patch, &p).unwrap();
        let dest = match mode {
            "same" => src.clone(),
            "case" => temp.0.join("SOURCE.BIN"),
            "link" => {
                fs::hard_link(&src, &out).unwrap();
                out.clone()
            }
            _ => patch.clone(),
        };
        run(&src, &patch, &dest, u64::MAX, b"", &expected, mode);
        if mode == "link" {
            fs::remove_file(&out).unwrap();
        }
    }
    assert!(fs::read_dir(&temp.0).unwrap().all(|e| !e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".rattle-vcdiff-")));
}

#[test]
fn dense_retry_and_unwritable_output() {
    let temp = Scratch::new("retry");
    let (src, patch, out) = (temp.0.join("old"), temp.0.join("patch"), temp.0.join("out"));
    let old = b"source";
    fs::write(&src, old).unwrap();
    // This patch looks dense but expands much further than the scratch
    // estimate. The decoder must reread the source starting at byte zero.
    let literal = vec![7; 32768];
    let mut p = HEADER.to_vec();
    let mut codes = vec![1];
    codes.extend(var(literal.len()));
    codes.push(0);
    codes.extend(var(3 * MIB));
    codes.extend([19, 6]);
    let mut data = literal.clone();
    data.push(8);
    let mut expected = literal;
    expected.resize(expected.len() + 3 * MIB, 8);
    expected.extend(old);
    p.extend(window(
        (1, old.len(), 0),
        expected.len(),
        &data,
        &codes,
        &[0],
    ));
    fs::write(&patch, p).unwrap();
    run(&src, &patch, &out, u64::MAX, b"", &expected, "rewind");
    let result = Command::new(TOOL)
        .arg(&src)
        .arg(&patch)
        .arg(&temp.0)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(3));
    assert_eq!(fs::read(&src).unwrap(), old);
}

#[test]
fn sparse_cache_boundary_and_collision() {
    let temp = Scratch::new("cache");
    let (src, patch, out) = (temp.0.join("old"), temp.0.join("patch"), temp.0.join("out"));
    let len = 8 * MIB + 32777;
    let mut old = vec![0; len];
    let mut codes = Vec::new();
    let mut addresses = Vec::new();
    let mut expected = Vec::new();
    for (at, b) in [(32765, 1), (8 * MIB + 32765, 17), (32765, 1), (len - 4, 29)] {
        let n = if at == len - 4 { 4 } else { 8 };
        for i in 0..n {
            old[at + i] = b + i as u8;
        }
        codes.push(16 + n as u8);
        addresses.extend(var(at));
        expected.extend_from_slice(&old[at..at + n]);
    }
    let mut p = HEADER.to_vec();
    p.extend(window((1, len, 0), expected.len(), &[], &codes, &addresses));
    fs::write(&src, old).unwrap();
    fs::write(&patch, p).unwrap();
    run(&src, &patch, &out, u64::MAX, b"", &expected, "cache");
}

#[test]
fn null_device_input_and_streaming_output() {
    let temp = Scratch::new("device");
    let old = temp.0.join("source");
    let patch = temp.0.join("delta");
    let out = temp.0.join("result");
    fs::write(&old, b"").unwrap();
    #[cfg(windows)]
    let devices = ["NUL", "nul", r"\\.\NUL"];
    #[cfg(not(windows))]
    let devices = ["/dev/null"];

    for history in [false, true] {
        let n = if history { 8 * MIB + 431 } else { 3 * MIB };
        let mut p = HEADER.to_vec();
        let mut codes = vec![8, 19];
        codes.extend(var(n - 7));
        p.extend(window((0, 0, 0), n, b"patch\0\xff", &codes, &[0]));
        let mut expected = b"patch\0\xff".repeat(n / 7 + 1);
        expected.truncate(n);
        if history {
            let mut copy = vec![19];
            copy.extend(var(4 * MIB));
            p.extend(window((2, 8 * MIB, 0), 4 * MIB, &[], &copy, &[0]));
            expected.extend_from_within(..4 * MIB);
        }
        fs::write(&patch, &p).unwrap();
        let size = expected.len() as u64;
        for name in devices {
            let device = Path::new(name);
            run(device, &patch, &out, size, b"", &expected, name);
            for short in [0, 1] {
                let got = Command::new(TOOL)
                    .arg(&old)
                    .arg(&patch)
                    .arg(device)
                    .arg((size - short).to_string())
                    .env("TMPDIR", &temp.0)
                    .env("TMP", &temp.0)
                    .env("TEMP", &temp.0)
                    .output()
                    .unwrap();
                let message = if short == 1 {
                    "ERR:OutputTooSmall\n"
                } else {
                    ""
                };
                assert_eq!(got.status.code(), Some(short as i32), "{name}: {got:?}");
                assert!(got.stdout.is_empty());
                assert_eq!(got.stderr, message.as_bytes());
                assert!(fs::read_dir(&temp.0).unwrap().all(|entry| !entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".rattle-vcdiff-")));
            }
        }
    }
    // On Unix this name is an ordinary file, even in the current directory.
    #[cfg(unix)]
    {
        let dest = temp.0.join("NUL");
        let result = Command::new(TOOL)
            .current_dir(&temp.0)
            .arg(&old)
            .arg(&patch)
            .arg("NUL")
            .output()
            .unwrap();
        assert!(result.status.success());
        assert_eq!(fs::read(dest).unwrap(), fs::read(out).unwrap());
    }
}

// Construct the expected Adler-32 independently of the SIMD implementation.
fn checked_window(
    dict: (u8, usize, usize),
    target: &[u8],
    data: &[u8],
    codes: &[u8],
    addresses: &[u8],
) -> Vec<u8> {
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in target {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    let mut out = vec![dict.0 | 4];
    if dict.0 != 0 {
        out.extend(var(dict.1));
        out.extend(var(dict.2));
    }
    let mut body = var(target.len());
    body.push(0);
    for section in [data, codes, addresses] {
        body.extend(var(section.len()));
    }
    body.extend(((b << 16) | a).to_be_bytes());
    for section in [data, codes, addresses] {
        body.extend(section);
    }
    out.extend(var(body.len()));
    out.extend(body);
    out
}

#[test]
fn checked_history_across_flush_and_aliases() {
    let temp = Scratch::new("checkhistory");
    let src = temp.0.join("old");
    let patch = temp.0.join("delta");
    let out = temp.0.join("out");
    fs::write(&src, b"").unwrap();
    let size = 8 * MIB + 31;
    let mut target = vec![b'x'; size];
    let mut codes = vec![0];
    codes.extend(var(size));
    let mut p = HEADER.to_vec();
    p.extend(window((0, 0, 0), 3, b"old", &[4], &[]));
    let first = p.len();
    p.extend(checked_window((0, 0, 0), &target, b"x", &codes, &[]));
    p.extend(checked_window((0, 0, 0), &[], &[], &[], &[]));
    p.extend(checked_window((2, 5, 0), b"oldxx", &[], &[21], &[0]));
    target.splice(..0, b"old".iter().copied());
    target.extend_from_slice(b"oldxx");
    fs::write(&patch, &p).unwrap();
    run(
        &src,
        &patch,
        &out,
        u64::MAX,
        b"",
        &target,
        "checked history",
    );
    run(
        &src,
        &patch,
        &patch,
        u64::MAX,
        b"",
        &target,
        "checked patch alias",
    );
    p[first + 2 + var(size).len() + 4] ^= 1;
    p.push(0xff);
    fs::write(&patch, &p).unwrap();
    run(
        &src,
        &patch,
        &out,
        u64::MAX,
        b"ERR:ChecksumMismatch\n",
        &target,
        "earliest error",
    );
}

#[test]
fn independent_windows_and_ordered_failure() {
    let temp = Scratch::new("parallel");
    let src = temp.0.join("old");
    let patch = temp.0.join("delta");
    let out = temp.0.join("out");
    fs::write(&src, b"").unwrap();
    let size = 8 * MIB;
    let mut p = HEADER.to_vec();
    let mut codes = vec![0];
    codes.extend(var(size));
    let mut near = 0;
    for i in 0..9u8 {
        if i == 2 {
            near = p.len();
            p.extend(checked_window((0, 0, 0), &vec![i; size], &[i], &codes, &[]));
        } else {
            p.extend(window((0, 0, 0), size, &[i], &codes, &[]));
        }
    }
    let execute = || {
        Command::new(TOOL)
            .arg(&src)
            .arg(&patch)
            .arg(&out)
            .arg("--max-output-bytes")
            .arg((9 * size).to_string())
            .output()
            .unwrap()
    };
    fs::write(&patch, &p).unwrap();
    let result = execute();
    assert!(result.status.success(), "{:?}", result.stderr);
    let mut file = File::open(&out).unwrap();
    let mut chunk = vec![0; 65536];
    for i in 0..9u8 {
        for _ in 0..size / chunk.len() {
            file.read_exact(&mut chunk).unwrap();
            assert!(chunk.iter().all(|&b| b == i));
        }
    }
    assert_eq!(file.read(&mut chunk).unwrap(), 0);
    drop(file);
    fs::remove_file(&out).unwrap();
    // Damage a checked window, then a later instruction in another job.
    assert_eq!(p[near], 4);
    p[near + 2 + var(size).len() + 4] ^= 1;
    let last = p.len() - 1;
    p[last] ^= 1;
    fs::write(&patch, &p).unwrap();
    for existing in [false, true] {
        if existing {
            fs::write(&out, KEEP).unwrap();
        }
        let result = execute();
        assert_eq!(result.status.code(), Some(1));
        assert_eq!(result.stderr, b"ERR:ChecksumMismatch\n");
        if existing {
            assert_eq!(fs::read(&out).unwrap(), KEEP);
        } else {
            assert!(!out.exists());
        }
    }
}

#[test]
fn sparse_readback_and_independent_tail() {
    let temp = Scratch::new("readback");
    let src = temp.0.join("old");
    let patch = temp.0.join("delta");
    let out = temp.0.join("out");
    let seed: Vec<u8> = (0..10007).map(|k| (k * 37) as u8).collect();
    fs::write(&src, &seed).unwrap();
    let mut p = HEADER.to_vec();
    let mut expected = Vec::new();
    // A second window tests absolute file positions with a nonzero base.
    for _ in 0..2 {
        let mut codes = vec![19];
        codes.extend(var(seed.len()));
        let mut addresses = vec![0];
        let mut bytes = seed.clone();
        for (pos, count) in [(817, 31), (307, 100033), (110000, 80000)] {
            codes.push(19);
            codes.extend(var(count));
            addresses.extend(var(seed.len() + pos));
            for i in 0..count {
                bytes.push(bytes[pos + i]);
            }
        }
        codes.push(2);
        bytes.push(33);
        p.extend(window(
            (1, seed.len(), 0),
            bytes.len(),
            b"!",
            &codes,
            &addresses,
        ));
        expected.extend(bytes);
    }
    fs::write(&patch, &p).unwrap();
    run(
        &src,
        &patch,
        &out,
        u64::MAX,
        b"",
        &expected,
        "fresh readback",
    );
    run(
        &src,
        &patch,
        &out,
        u64::MAX,
        b"",
        &expected,
        "existing path",
    );
}
