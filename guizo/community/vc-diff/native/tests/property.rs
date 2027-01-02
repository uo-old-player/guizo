//! Bounded public-API tests independent of generate.py. Reproduce one case by
//! setting VCDIFF_SEED to its decimal seed and VCDIFF_CASES_COUNT to 1.
//! Run "cargo miri test --test property smoke" without any environment access.
#![forbid(unsafe_code)]

use rattle_vcdiff_native::{decode, decode_avx2, decode_avx512, DecodeError};
use std::io::{BufReader, Read};
use std::process::{Command, Stdio};

type Decoder = fn(&[u8], &[u8], &mut [u8]) -> Result<usize, DecodeError>;

fn check(label: &str, source: &[u8], patch: &[u8], cap: usize, want: Result<&[u8], &str>) {
    let variants: [(&str, Decoder); 3] = [
        ("decode", decode),
        ("decode_avx2", decode_avx2),
        ("decode_avx512", decode_avx512),
    ];
    // Vary alignment and initial contents. Compare the entire remaining slice,
    // even for zero-byte successes. Failed calls have no frame guarantee.
    let start = 1 + patch.len() % 64;
    let mut storage = vec![0; start + cap + 64];
    for (variant, (name, decode)) in variants.into_iter().enumerate() {
        let pattern = |i: usize| (i * 73 + variant * 59 + 17) as u8;
        for (i, byte) in storage.iter_mut().enumerate() {
            *byte = pattern(i);
        }
        let got = decode(source, patch, &mut storage[start..start + cap]);
        let context = || format!("{label} {name} capacity={cap}");
        assert_eq!(
            got.map_err(|err| format!("{err:?}")),
            want.map(<[u8]>::len).map_err(str::to_owned),
            "{}",
            context()
        );
        if let Ok(bytes) = want {
            let prefix = &storage[start..start + bytes.len()];
            if let Some(i) = prefix.iter().zip(bytes).position(|(a, b)| a != b) {
                panic!(
                    "{} byte {i}: got {}, expected {}",
                    context(),
                    prefix[i],
                    bytes[i]
                );
            }
        }
        let written = want.map_or(cap, <[u8]>::len);
        for i in (0..start).chain(start + written..storage.len()) {
            assert_eq!(
                storage[i],
                pattern(i),
                "{} changed buffer byte {i}",
                context()
            );
        }
    }
}

const HEADER: &[u8] = b"\xd6\xc3\xc4\0\0";
const APP: &[u8] = b"\xd6\xc3\xc4\0\x04";

#[test]
fn smoke_precedence() {
    #[rustfmt::skip]
    let cases = [
        (APP, &[0x90, 128, 128, 128][..], 0, "TruncatedVarint"),
        (APP, &[0x90, 128, 128, 128, 0], 0, "IntegerOverflow"),
        (APP, &[2, 0], 0, "Truncated"),
        (APP, &[0], 0, "InvalidWindowBounds"),
        (HEADER, &[15], 0, "UnsupportedFeature"),
        (HEADER, &[7], 0, "InvalidWindowBounds"),
        // A missing checksum byte inside a complete body wins over capacity.
        (HEADER, &[4, 8, 5, 0, 0, 0, 0, 0, 0, 0], 0, "InvalidWindowBounds"),
        (HEADER, &[4, 9, 5, 0, 0, 0, 0, 0, 0, 0], 0, "Truncated"),
        // Bad opcode size, missing address, wrong checksum and bad next window.
        (HEADER, &[4, 10, 3, 0, 0, 1, 0, 0, 0, 0, 0, 20, 15], 2, "OutputTooSmall"),
        (HEADER, &[4, 10, 3, 0, 0, 1, 0, 0, 0, 0, 0, 20, 15], 3, "SizeMismatch"),
        (HEADER, &[4, 10, 4, 0, 0, 1, 0, 0, 0, 0, 0, 20, 15], 4, "TruncatedVarint"),
        (HEADER, &[4, 10, 0, 0, 1, 0, 0, 0, 0, 0, 0, 1, 15], 0, "InvalidWindowBounds"),
        (HEADER, &[4, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 15], 0, "ChecksumMismatch"),
    ];
    for (header, tail, cap, error) in cases {
        check(
            &format!("{tail:?}"),
            &[],
            &[header, tail].concat(),
            cap,
            Err(error),
        );
    }
    let empty = [APP, &[128, 0, 4, 9, 0, 0, 0, 0, 0, 0, 0, 0, 1]].concat();
    check("empty checked window", &[], &empty, 64, Ok(&[]));
}

// Compute each byte's contribution directly, independently of the decoder's
// rolling or blocked Adler-32 loops. The generated windows are below 1 KiB.
fn checksum(bytes: &[u8]) -> [u8; 4] {
    let n = bytes.len() as u32;
    let mut a = 1;
    let mut b = n;
    for (i, &byte) in bytes.iter().enumerate() {
        a += u32::from(byte);
        b += (n - i as u32) * u32::from(byte);
    }
    ((b % 65521) << 16 | (a % 65521)).to_be_bytes()
}

fn trial(seed: u64) {
    let mut state = seed;
    let mut byte = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 56) as u8
    };
    let label = format!("seed={seed}");
    let source: Vec<u8> = (0..160).map(|_| byte()).collect();
    let offset = byte() % 64;
    let period = 1 + byte() % 96;
    let copies = 4 + byte() % 124;
    let run = byte() % 127;
    let fill = byte();
    let literal = byte();
    let dict = &source[offset as usize..][..period as usize];
    // COPY the dictionary, expand that seed by HERE, then RUN. The second
    // window uses the first as its dictionary for the paired COPY 4 + ADD 1.
    let first_len = usize::from(period) + usize::from(copies) + usize::from(run);
    let mut want: Vec<u8> = dict
        .iter()
        .copied()
        .cycle()
        .take(first_len - run as usize)
        .collect();
    want.resize(first_len, fill);
    let mut patch = APP.to_vec();
    patch.extend(std::iter::repeat_n(128, (byte() % 97) as usize));
    patch.extend([3, byte(), 0, byte(), 5, period, offset]);
    let len = if first_len < 128 {
        vec![first_len as u8]
    } else {
        vec![128 | (first_len >> 7) as u8, (first_len & 127) as u8]
    };
    // Redundant zero groups on the size and both addresses are deliberate.
    let codes = [19, 128, period, 35, copies, 0, run];
    let addresses = [128, 0, 128, period];
    patch.push((len.len() + 4 + 4 + 1 + codes.len() + addresses.len()) as u8);
    patch.extend(len);
    patch.extend([0, 1, codes.len() as u8, addresses.len() as u8]);
    let sum_at = patch.len();
    patch.extend(checksum(&want));
    patch.push(fill);
    patch.extend(codes);
    patch.extend(addresses);
    check(&label, &source, &patch, want.len(), Ok(&want));

    // A one-byte shift crosses the source boundary, unless the segment
    // itself is just one byte. Then the start address is already invalid.
    let address_at = patch.len() - 3;
    patch[address_at] = 1;
    let error = if period == 1 {
        "InvalidAddress"
    } else {
        "CrossSegmentCopy"
    };
    check(&label, &source, &patch, first_len, Err(error));
    patch[address_at] = 0;

    let at = byte() as usize % (first_len - 3).min(128);
    let second = [want[at], want[at + 1], want[at + 2], want[at + 3], literal];
    patch.extend([6, 4, at as u8, 12, 5, 0, 1, 1, 1]);
    patch.extend(checksum(&second));
    patch.extend([literal, 247, 0]);
    want.extend(second);
    let cap = want.len() + 1 + byte() as usize;
    check(&label, &source, &patch, cap, Ok(&want));
    check(
        &label,
        &source,
        &patch,
        want.len() - 1,
        Err("OutputTooSmall"),
    );

    // The second checksum covers just this window. Corrupt its literal.
    let literal_at = patch.len() - 3;
    patch[literal_at] ^= 1 << (byte() % 8);
    check(&label, &source, &patch, cap, Err("ChecksumMismatch"));
    patch[literal_at] = literal;

    patch[sum_at + (byte() % 4) as usize] ^= 1 << (byte() % 8);
    patch.push(15);
    check(&label, &source, &patch, cap, Err("ChecksumMismatch"));
    check(
        &label,
        &source,
        &patch,
        first_len - 1,
        Err("OutputTooSmall"),
    );
}

#[test]
fn smoke_windows() {
    for seed in [0, 1, 3284] {
        trial(seed);
    }
}

fn settings() -> (u64, u64) {
    let number = |name, fallback| match std::env::var(name) {
        Ok(value) => value
            .parse::<u64>()
            .unwrap_or_else(|_| panic!("invalid {name}")),
        Err(std::env::VarError::NotPresent) => fallback,
        Err(err) => panic!("{name}: {err}"),
    };
    let count = number("VCDIFF_CASES_COUNT", 512);
    assert!(count > 0 && count <= u64::MAX / 6);
    (number("VCDIFF_SEED", 3284), count)
}

#[test]
#[cfg_attr(miri, ignore = "use the fixed smoke subset under Miri")]
fn seeded_windows() {
    let (seed, count) = settings();
    for index in 0..count {
        trial(seed.wrapping_add(index));
    }
    println!("Passed {count} window trials starting with seed {seed}");
}

// One explicitly requested Python oracle process feeds all three entry points.
// Its records have six little-endian u32s (capacity and five field sizes),
// then label, source, patch, error name and output. No temporary corpus.
#[test]
#[ignore = "requires Python 3 and the repository's independent v02 oracle"]
fn python_parity() {
    let (seed, count) = settings();
    let mut command = Command::new(if cfg!(windows) { "python" } else { "python3" });
    command
        .arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("check-parity.py"))
        .arg("--seed")
        .arg(seed.to_string())
        .arg("--cases")
        .arg(count.to_string());
    if let Some(path) = std::env::var_os("VCDIFF_RATTLE") {
        command.arg("--rattle").arg(path);
    }
    let mut child = command.stdout(Stdio::piped()).spawn().unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut records = 0;
    loop {
        let mut number = || {
            let mut bytes = [0; 4];
            reader
                .read_exact(&mut bytes)
                .expect("truncated oracle stream");
            u32::from_le_bytes(bytes)
        };
        let cap = number();
        if cap == u32::MAX {
            break;
        }
        assert!(cap <= 1 << 20);
        let sizes: [u32; 5] = std::array::from_fn(|_| number());
        let [label, src, patch, error, output] = sizes.map(|size| {
            assert!(size <= 1 << 20);
            let mut bytes = vec![0; size as usize];
            reader.read_exact(&mut bytes).unwrap();
            bytes
        });
        let want = if error.is_empty() {
            Ok(output.as_slice())
        } else {
            assert!(output.is_empty());
            Err(std::str::from_utf8(&error).unwrap())
        };
        check(
            std::str::from_utf8(&label).unwrap(),
            &src,
            &patch,
            cap as usize,
            want,
        );
        records += 1;
    }
    assert_eq!(reader.read(&mut [0]).unwrap(), 0);
    assert!(child.wait().unwrap().success());
    assert!(records > count * 6);
}
