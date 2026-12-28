// Copyright 2012-2015 The Rust Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution and at
// http://rust-lang.org/COPYRIGHT.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.
//
// From unicode-normalization 0.1.25 (https://github.com/unicode-rs/unicode-normalization), commit
// 5a69b3bafb625caccdec7871a42bed0d9a6604d1.
// Modified by the Guizo project: no `unsafe`, so `char::from_u32` makes the characters of Hangul.
// The CJK variants are not here.

//! The decomposition and the composition of one character.

use crate::lookups::{canonical_fully_decomposed, compatibility_fully_decomposed, composition_table};

/// Gives each character of the canonical decomposition of `c` to `emit_char`.
pub fn decompose_canonical<F: FnMut(char)>(c: char, emit_char: F) {
    decompose(c, canonical_fully_decomposed, emit_char)
}

/// Gives each character of the compatibility decomposition of `c` to `emit_char`.
pub fn decompose_compatible<F: FnMut(char)>(c: char, emit_char: F) {
    decompose(c, either_fully_decomposed, emit_char)
}

fn either_fully_decomposed(c: char) -> Option<&'static [char]> {
    match compatibility_fully_decomposed(c) {
        Some(found) => Some(found),
        None => canonical_fully_decomposed(c),
    }
}

fn decompose<D, F>(c: char, decompose_char: D, mut emit_char: F)
where
    D: Fn(char) -> Option<&'static [char]>,
    F: FnMut(char),
{
    // 7-bit ASCII never decomposes.
    if c <= '\x7f' {
        emit_char(c);
        return;
    }

    let code = c as u32;
    if code >= S_BASE && code < S_BASE + S_COUNT {
        decompose_hangul(code - S_BASE, emit_char);
        return;
    }

    if let Some(decomposed) = decompose_char(c) {
        for &d in decomposed {
            emit_char(d);
        }
        return;
    }

    emit_char(c);
}

/// The canonical composition of two characters, if there is one.
pub fn compose(a: char, b: char) -> Option<char> {
    match compose_hangul(a as u32, b as u32) {
        Some(c) => Some(c),
        None => composition_table(a, b),
    }
}

// The constants of section 3.12 of the Unicode Standard, Conjoining Jamo Behavior.
const S_BASE: u32 = 0xAC00;
const L_BASE: u32 = 0x1100;
const V_BASE: u32 = 0x1161;
const T_BASE: u32 = 0x11A7;
const L_COUNT: u32 = 19;
const V_COUNT: u32 = 21;
const T_COUNT: u32 = 28;
const N_COUNT: u32 = V_COUNT * T_COUNT;
const S_COUNT: u32 = L_COUNT * N_COUNT;

// The parts of a syllable of Hangul, by its place in the block.
fn decompose_hangul<F: FnMut(char)>(s_index: u32, mut emit_char: F) {
    if let Some(leading) = char::from_u32(L_BASE + s_index / N_COUNT) {
        emit_char(leading);
    }
    if let Some(vowel) = char::from_u32(V_BASE + (s_index % N_COUNT) / T_COUNT) {
        emit_char(vowel);
    }
    let t_index = s_index % T_COUNT;
    if t_index > 0 {
        if let Some(trailing) = char::from_u32(T_BASE + t_index) {
            emit_char(trailing);
        }
    }
}

fn compose_hangul(a: u32, b: u32) -> Option<char> {
    // A leading consonant and a vowel make an LV syllable.
    if a >= L_BASE && a < L_BASE + L_COUNT && b >= V_BASE && b < V_BASE + V_COUNT {
        return char::from_u32(S_BASE + (a - L_BASE) * N_COUNT + (b - V_BASE) * T_COUNT);
    }
    // An LV syllable and a trailing consonant make an LVT syllable. T_BASE itself is no consonant.
    if a >= S_BASE && a < S_BASE + S_COUNT && b > T_BASE && b < T_BASE + T_COUNT && (a - S_BASE) % T_COUNT == 0 {
        return char::from_u32(a + (b - T_BASE));
    }
    None
}
