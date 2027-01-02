//! Intrinsic equivalents of the vector loops in checksum/fast/src/lib.rt.
//! The generated code selects blocks of at most 4096 bytes and combines them
//! modulo 65521. Within one block both sums start at zero. Even the largest
//! weighted sum, 255 * 4096 * 4097 / 2, fits in a signed 32-bit lane.

/// None selects the generated eight-row portable implementation.
#[inline]
#[allow(unsafe_code)]
pub(super) fn selected<const WIDTH: usize>(bytes: &[u8]) -> Option<u64> {
    if bytes.len() < 32 {
        return None;
    }
    #[cfg(all(target_arch = "x86_64", not(miri)))]
    {
        if WIDTH == 64
            && bytes.len() >= 64
            && is_x86_feature_detected!("avx512f")
            && is_x86_feature_detected!("avx512vnni")
        {
            // SAFETY: Both target features were checked above.
            return Some(unsafe { x86::vnni(bytes) });
        }
        if is_x86_feature_detected!("avx2") {
            // SAFETY: The CPU and OS support AVX2.
            return Some(unsafe { x86::avx2(bytes) });
        }
    }
    #[cfg(all(target_arch = "aarch64", not(miri)))]
    if std::arch::is_aarch64_feature_detected!("neon") {
        // SAFETY: NEON was checked above.
        return Some(unsafe { arm::neon(bytes) });
    }
    None
}

#[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
const fn weights<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    let mut i = 0;
    while i < N {
        bytes[i] = (N - i) as u8;
        i += 1;
    }
    bytes
}

#[cfg(all(any(target_arch = "x86_64", target_arch = "aarch64"), not(miri)))]
#[inline]
fn finish(mut a: u32, mut b: u32, tail: &[u8]) -> u64 {
    for &byte in tail {
        a += u32::from(byte);
        b += a;
    }
    (u64::from(b) << 32) | u64::from(a)
}

// Each vector of N bytes adds N times the previous first sum to the
// second sum, plus the dot product with descending weights N through 1.
#[cfg(all(target_arch = "x86_64", not(miri)))]
#[allow(unsafe_code)]
mod x86 {
    use super::{finish, weights};
    use std::arch::x86_64::*;

    #[target_feature(enable = "avx2")]
    fn reduce(v: __m256i) -> u32 {
        let four = _mm_add_epi32(_mm256_castsi256_si128(v), _mm256_extracti128_si256::<1>(v));
        let two = _mm_add_epi32(four, _mm_shuffle_epi32::<0x4e>(four));
        _mm_cvtsi128_si32(_mm_add_epi32(two, _mm_shuffle_epi32::<0xb1>(two))) as u32
    }

    #[target_feature(enable = "avx2")]
    pub(super) fn avx2(bytes: &[u8]) -> u64 {
        const WEIGHTS: [u8; 32] = weights();
        // SAFETY: The unaligned load reads exactly the 32 bytes in WEIGHTS.
        let positions = unsafe { _mm256_loadu_si256(WEIGHTS.as_ptr().cast()) };
        let ones = _mm256_set1_epi8(1);
        let pairs = _mm256_set1_epi16(1);
        let mut a = _mm256_setzero_si256();
        let mut b = _mm256_setzero_si256();
        let (vectors, tail) = bytes.as_chunks::<32>();
        for vector in vectors {
            // SAFETY: Each vector is a complete, possibly unaligned [u8; 32].
            let x = unsafe { _mm256_loadu_si256(vector.as_ptr().cast()) };
            // The saturating pair sums are at most 255 * (32 + 31) = 16065.
            let weighted = _mm256_madd_epi16(_mm256_maddubs_epi16(x, positions), pairs);
            let sum = _mm256_madd_epi16(_mm256_maddubs_epi16(x, ones), pairs);
            b = _mm256_add_epi32(b, _mm256_add_epi32(_mm256_slli_epi32::<5>(a), weighted));
            a = _mm256_add_epi32(a, sum);
        }
        finish(reduce(a), reduce(b), tail)
    }

    #[target_feature(enable = "avx512f,avx512vnni")]
    pub(super) fn vnni(bytes: &[u8]) -> u64 {
        const WEIGHTS: [u8; 64] = weights();
        // SAFETY: The unaligned load reads exactly the 64 bytes in WEIGHTS.
        let positions = unsafe { _mm512_loadu_si512(WEIGHTS.as_ptr().cast()) };
        let ones = _mm512_set1_epi32(0x01010101);
        let zero = _mm512_setzero_si512();
        let (mut a, mut b) = (zero, zero);
        let (vectors, tail) = bytes.as_chunks::<64>();
        for vector in vectors {
            // SAFETY: Each vector is a complete, possibly unaligned [u8; 64].
            let x = unsafe { _mm512_loadu_si512(vector.as_ptr().cast()) };
            let weighted = _mm512_dpbusd_epi32(_mm512_slli_epi32::<6>(a), x, positions);
            b = _mm512_add_epi32(b, weighted);
            a = _mm512_add_epi32(a, _mm512_dpbusd_epi32(zero, x, ones));
        }
        finish(
            _mm512_reduce_add_epi32(a) as u32,
            _mm512_reduce_add_epi32(b) as u32,
            tail,
        )
    }
}

#[cfg(all(target_arch = "aarch64", not(miri)))]
#[allow(unsafe_code)]
mod arm {
    use super::{finish, weights};
    use std::arch::aarch64::*;

    #[target_feature(enable = "neon")]
    pub(super) fn neon(bytes: &[u8]) -> u64 {
        const WEIGHTS: [u8; 32] = weights();
        // SAFETY: Two unaligned 16-byte loads cover exactly WEIGHTS.
        let positions = unsafe { vld1q_u8_x2(WEIGHTS.as_ptr()) };
        let mut a = vdupq_n_u32(0);
        let mut b = vdupq_n_u32(0);
        let (vectors, tail) = bytes.as_chunks::<32>();
        for vector in vectors {
            // SAFETY: The pair of loads fits one complete [u8; 32].
            let x = unsafe { vld1q_u8_x2(vector.as_ptr()) };
            // Sum the four products in each column. Even the heaviest
            // column fits u16 since 255 * (32 + 24 + 16 + 8) = 20400.
            let mut weighted = vmull_u8(vget_low_u8(x.0), vget_low_u8(positions.0));
            weighted = vmlal_high_u8(weighted, x.0, positions.0);
            weighted = vmlal_u8(weighted, vget_low_u8(x.1), vget_low_u8(positions.1));
            weighted = vmlal_high_u8(weighted, x.1, positions.1);
            b = vpadalq_u16(vaddq_u32(b, vshlq_n_u32::<5>(a)), weighted);
            a = vpadalq_u16(a, vaddq_u16(vpaddlq_u8(x.0), vpaddlq_u8(x.1)));
        }
        finish(vaddvq_u32(a), vaddvq_u32(b), tail)
    }
}
