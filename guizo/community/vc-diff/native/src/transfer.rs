//! Safe Rust equivalent of the inline copy used by the Rattle backend.
//! Source and destination never alias. Overlapping end stores copy the same
//! bytes twice and stay within the exact slice, including a one-byte tail.
#![forbid(unsafe_code)]

#[inline(always)]
fn edges<const N: usize>(to: &mut [u8], from: &[u8]) {
    let last = from.len() - N;
    to[..N].copy_from_slice(&from[..N]);
    to[last..].copy_from_slice(&from[last..]);
}

#[inline(always)]
pub(super) fn copy(to: &mut [u8], from: &[u8]) {
    assert_eq!(to.len(), from.len());
    match from.len() {
        0 => (),
        1 => to[0] = from[0],
        2..=3 => edges::<2>(to, from),
        4..=7 => edges::<4>(to, from),
        8..=16 => edges::<8>(to, from),
        17..=32 => edges::<16>(to, from),
        33..=64 => edges::<32>(to, from),
        65..=65536 => {
            let last = from.len() - 64;
            let (src, _) = from[64..from.len() - 1].as_chunks::<64>();
            let (dst, _) = to[64..].as_chunks_mut::<64>();
            for (a, b) in dst.iter_mut().zip(src) {
                *a = *b;
            }
            to[..64].copy_from_slice(&from[..64]);
            to[last..].copy_from_slice(&from[last..]);
        }
        _ => to.copy_from_slice(from),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn exact_ranges() {
        let bytes: Vec<_> = (0..66000).map(|i| (i * 11 + i / 17) as u8).collect();
        let mut out = vec![0; 66000];
        for n in (0..=256).chain([4095, 4096, 4097, 65535, 65536, 65537]) {
            let at = n % 67 + 1;
            let start = n % 71 + 1;
            out[at - 1..=at + n].fill(0xa5);
            super::copy(&mut out[at..at + n], &bytes[start..start + n]);
            assert_eq!(&out[at..at + n], &bytes[start..start + n]);
            assert_eq!([out[at - 1], out[at + n]], [0xa5; 2]);
        }
    }
}
