use super::{
    checksum_word, decode, decode_avx2, decode_avx512, delta, digest, header, reference::adler32,
    window, DecodeError::*,
};

#[test]
fn whole_patch_and_incremental_windows_agree() {
    // Copy a nonzero source range, then use it as the next window's
    // dictionary for the paired COPY 4, ADD 1 instruction.
    let patch = [
        214, 195, 196, 0, 0, 1, 4, 2, 7, 4, 0, 0, 1, 1, 20, 0, 2, 4, 0, 8, 5, 0, 1, 1, 1, b'!',
        247, 0,
    ];
    let source = b"xxDATAyy";
    let mut all = [b'.'; 12];
    assert_eq!(decode(source, &patch, &mut all), Ok(9));
    assert_eq!(&all, b"DATADATA!...");

    let mut rest = header(&patch).unwrap();
    let mut out = [b'.'; 12];
    assert_eq!(window(source, &mut rest, &mut out, 0), Ok(4));
    assert_eq!(rest, &patch[16..]);
    assert_eq!(&out, b"DATA........");
    assert_eq!(window(source, &mut rest, &mut out, 4), Ok(9));
    assert!(rest.is_empty());
    assert_eq!(out, all);
    assert_eq!(window(source, &mut rest, &mut out, 13), Err(OutputTooSmall));
}

#[test]
fn overlapping_copy_doubles_through_both_block_sizes() {
    // ADD "ab", COPY 193 at address zero. The final block is partial.
    let body = [129, 67, 0, 2, 4, 1, b'a', b'b', 3, 19, 129, 65, 0];
    for decode_delta in [delta::<0>, delta::<32>, delta::<64>] {
        let mut out = [b'.'; 198];
        assert_eq!(decode_delta(b"", &body, &mut out, false), Ok(195));
        for (i, &byte) in out[..195].iter().enumerate() {
            assert_eq!(byte, b"ab"[i % 2]);
        }
        assert_eq!(&out[195..], b"...");
    }
}

#[test]
fn repeat_byte_and_fixed_literals_leave_the_tail_alone() {
    let mut out = [b'.'; 6];
    assert_eq!(
        delta::<0>(b"", &[5, 0, 1, 2, 0, b'X', 0, 5], &mut out, false),
        Ok(5)
    );
    assert_eq!(&out, b"XXXXX.");
    assert_eq!(
        delta::<0>(b"", &[3, 0, 3, 2, 0, 1, 2, 3, 3, 2], &mut out, false),
        Ok(3)
    );
    assert_eq!(&out, b"\x01\x02\x03XX.");
}

#[test]
fn layout_precedes_capacity_and_capacity_precedes_instructions() {
    let body = [4, 0, 0, 1, 1, 20, 1];
    assert_eq!(
        delta::<0>(b"DICT", &body[..6], &mut [], false),
        Err(InvalidWindowBounds)
    );
    assert_eq!(
        delta::<0>(b"DICT", &body, &mut [], false),
        Err(OutputTooSmall)
    );
    assert_eq!(
        delta::<0>(b"DICT", &body, &mut [0; 4], false),
        Err(CrossSegmentCopy)
    );
    assert_eq!(
        delta::<0>(b"", &body, &mut [0; 4], false),
        Err(InvalidAddress)
    );
}

#[test]
fn overflow_needs_another_group_in_the_same_delta() {
    let mut rest = &[0, 4, 144, 128, 128, 128, 0][..];
    assert_eq!(window(b"", &mut rest, &mut [], 0), Err(TruncatedVarint));
    assert_eq!(rest, &[0]);
    assert_eq!(
        delta::<0>(b"", &[144, 128, 128, 128, 0], &mut [], false),
        Err(IntegerOverflow)
    );
}

#[test]
fn visitor_checks_external_length_bounds() {
    for (dict, size) in [(usize::MAX, 1), (0, usize::MAX)] {
        let got = super::visit::<super::DecodeError>(dict, size, b"", b"", b"", |_| Ok(()));
        assert_eq!(got, Err(IntegerOverflow));
    }
}

#[test]
fn window_checksum_matches_bytewise_reference() {
    assert_eq!(checksum_word(&[0x84, 0xb9, 1, 0xf7, 99]), 0x84b901f7);
    let mut bytes = [0; 8231];
    let mut next = 92u8;
    for byte in &mut bytes {
        next = next.wrapping_mul(73).wrapping_add(41);
        *byte = next;
    }
    // Pinned zlib answer for a misaligned input with two full blocks.
    assert_eq!(adler32(&bytes[3..]), 0x84b901f7);
    for i in 0..=128 {
        let start = i % 64;
        let data = &bytes[start..start + i];
        for digest in [digest::<0>, digest::<32>, digest::<64>] {
            assert_eq!(digest(data), adler32(data), "start {start}, length {i}");
        }
    }
    for buffer in [&bytes[..], &[255u8; 8231][..]] {
        for n in [4095, 4096, 4097, 5553, 8192, 8228] {
            let data = &buffer[3..3 + n];
            let expected = adler32(data);
            assert_eq!(digest::<0>(data), expected);
            assert_eq!(digest::<32>(data), expected);
            assert_eq!(digest::<64>(data), expected);
        }
    }
}

#[test]
fn metadata_and_checked_windows_reset_the_checksum() {
    // Opaque metadata including NUL and a non-minimal varint length.
    let mut patch = vec![214, 195, 196, 0, 4, 128, 3, 255, 0, 4];
    // A four-byte source copy, then a paired copy from prior output and ADD.
    patch.extend([5, 4, 2, 11, 4, 0, 0, 1, 1]);
    patch.extend(adler32(b"DATA").to_be_bytes());
    patch.extend([20, 0, 6, 4, 0, 12, 5, 0, 1, 1, 1]);
    patch.extend(adler32(b"DATA!").to_be_bytes());
    patch.extend([b'!', 247, 0]);
    // Empty checked window. Its sum must be 1.
    patch.extend([4, 9, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(header(&patch), Ok(&patch[10..]));
    for decode in [decode, decode_avx2, decode_avx512] {
        let mut out = [b'.'; 12];
        assert_eq!(decode(b"xxDATAyy", &patch, &mut out), Ok(9));
        assert_eq!(&out, b"DATADATA!...");
        let mut bad = patch.clone();
        *bad.last_mut().unwrap() = 0;
        bad.push(255);
        assert_eq!(decode(b"xxDATAyy", &bad, &mut out), Err(ChecksumMismatch));
        assert_eq!(decode(b"xxdataYY", &patch, &mut out), Err(ChecksumMismatch));
    }
}

#[test]
fn checked_layout_then_capacity_then_instructions_then_checksum() {
    let body = [4, 0, 0, 1, 1, 0, 0, 0, 0, 20, 0];
    for delta in [delta::<0>, delta::<32>, delta::<64>] {
        assert_eq!(
            delta(b"DICT", &body[..10], &mut [], true),
            Err(InvalidWindowBounds)
        );
        assert_eq!(delta(b"DICT", &body, &mut [], true), Err(OutputTooSmall));
        assert_eq!(delta(b"", &body, &mut [0; 4], true), Err(InvalidAddress));
        assert_eq!(
            delta(b"DICT", &body, &mut [0; 4], true),
            Err(ChecksumMismatch)
        );
        let unused = [0, 0, 1, 0, 0, 0, 0, 0, 0, b'x'];
        assert_eq!(delta(b"", &unused, &mut [], true), Err(InvalidWindowBounds));
        let mut literals = vec![3, 0, 3, 2, 0];
        literals.extend(adler32(b"abc").to_be_bytes());
        literals.extend(b"abc\x03\x02");
        assert_eq!(delta(b"", &literals, &mut [0; 3], true), Ok(3));
        literals[5] ^= 1;
        assert_eq!(
            delta(b"", &literals, &mut [0; 3], true),
            Err(ChecksumMismatch)
        );
    }
}

#[test]
fn malformed_or_missing_metadata_and_flags() {
    assert_eq!(header(&[214, 195, 196, 0, 5, 128]), Err(UnsupportedFeature));
    assert_eq!(header(&[214, 195, 196, 0, 4, 128]), Err(TruncatedVarint));
    assert_eq!(header(&[214, 195, 196, 0, 4, 2, 1]), Err(Truncated));
    assert_eq!(header(&[214, 195, 196, 0, 4, 0]), Err(InvalidWindowBounds));
    for (flag, expected) in [
        (3, InvalidWindowBounds),
        (7, InvalidWindowBounds),
        (15, UnsupportedFeature),
    ] {
        assert_eq!(
            decode(b"", &[214, 195, 196, 0, 4, 0, flag], &mut []),
            Err(expected)
        );
    }
}

#[test]
fn short_writes_publish_only_the_requested_prefix() {
    // ADD 1 with 8 available bytes, then copy 4 dictionary bytes with
    // another 8 available. COPY 4 from the target sees only "aABCD".
    let mut body = vec![16, 0, 8, 4, 2];
    body.extend(adler32(b"aABCDaABCbcdefgh").to_be_bytes());
    body.extend(b"abcdefgh");
    body.extend([2, 20, 20, 8, 0, 8]);
    for delta in [delta::<0>, delta::<32>, delta::<64>] {
        let mut out = [b'.'; 24];
        assert_eq!(delta(b"ABCDEFGH", &body, &mut out, true), Ok(16));
        assert_eq!(&out, b"aABCDaABCbcdefgh........");
        // A final one-byte dictionary copy cannot store past this window,
        // even if the caller allocated extra room for later windows.
        assert_eq!(
            delta(b"ABCDEFGH", &[1, 0, 0, 2, 1, 19, 1, 0], &mut out, false),
            Ok(1)
        );
        assert_eq!(&out, b"AABCDaABCbcdefgh........");
    }
}

#[test]
fn visitor_keeps_tiles_and_backward_distances_in_instruction_order() {
    use super::Part::*;
    let mut parts = Vec::new();
    super::visit::<super::DecodeError>(4, 19, b"xy#", &[3, 21, 20, 20, 0, 4], &[4, 5, 0], |part| {
        parts.push(part);
        Ok(())
    })
    .unwrap();
    assert!(matches!(
        parts.as_slice(),
        [
            Literal(b"xy"),
            Tile(b"xy", 5),
            Back(6, 4),
            Read(0, 4),
            Fill(b'#', 4)
        ]
    ));
}
