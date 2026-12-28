// Copyright 2019 The Rust Project Developers. See the COPYRIGHT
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
// Modified by the Guizo project: the functions take a `&str`, and the stream-safe checks are not
// here.

use crate::decompose::Decompositions;
use crate::lookups::canonical_combining_class;
use crate::recompose::Recompositions;
use crate::tables;

/// What a quick look at a text can tell, without making the normalized text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IsNormalized {
    /// The text is in the form.
    Yes,
    /// The text is not in the form.
    No,
    /// Only the normalized text can tell.
    Maybe,
}

// https://unicode.org/reports/tr15/#Detecting_Normalization_Forms
fn quick_check<F: Fn(char) -> IsNormalized>(text: &str, is_allowed: F) -> IsNormalized {
    let mut last_class = 0u8;
    let mut result = IsNormalized::Yes;
    for c in text.chars() {
        // ASCII is allowed in every form, and its class is 0.
        if c <= '\x7f' {
            last_class = 0;
            continue;
        }

        let class = canonical_combining_class(c);
        if last_class > class && class != 0 {
            return IsNormalized::No;
        }
        match is_allowed(c) {
            IsNormalized::Yes => {}
            IsNormalized::No => return IsNormalized::No,
            IsNormalized::Maybe => result = IsNormalized::Maybe,
        }
        last_class = class;
    }
    result
}

/// A quick look at whether the text is in NFC.
pub fn is_nfc_quick(text: &str) -> IsNormalized {
    quick_check(text, tables::qc_nfc)
}

/// A quick look at whether the text is in NFKC.
pub fn is_nfkc_quick(text: &str) -> IsNormalized {
    quick_check(text, tables::qc_nfkc)
}

/// A quick look at whether the text is in NFD.
pub fn is_nfd_quick(text: &str) -> IsNormalized {
    quick_check(text, tables::qc_nfd)
}

/// A quick look at whether the text is in NFKD.
pub fn is_nfkd_quick(text: &str) -> IsNormalized {
    quick_check(text, tables::qc_nfkd)
}

// Whether what the iterator gives is the text itself.
fn same<I: Iterator<Item = char>>(text: &str, mut normalized: I) -> bool {
    for c in text.chars() {
        if normalized.next() != Some(c) {
            return false;
        }
    }
    normalized.next().is_none()
}

/// Whether the text is in NFC.
pub fn is_nfc(text: &str) -> bool {
    match is_nfc_quick(text) {
        IsNormalized::Yes => true,
        IsNormalized::No => false,
        IsNormalized::Maybe => same(text, Recompositions::new_canonical(text)),
    }
}

/// Whether the text is in NFKC.
pub fn is_nfkc(text: &str) -> bool {
    match is_nfkc_quick(text) {
        IsNormalized::Yes => true,
        IsNormalized::No => false,
        IsNormalized::Maybe => same(text, Recompositions::new_compatible(text)),
    }
}

/// Whether the text is in NFD.
pub fn is_nfd(text: &str) -> bool {
    match is_nfd_quick(text) {
        IsNormalized::Yes => true,
        IsNormalized::No => false,
        IsNormalized::Maybe => same(text, Decompositions::new_canonical(text)),
    }
}

/// Whether the text is in NFKD.
pub fn is_nfkd(text: &str) -> bool {
    match is_nfkd_quick(text) {
        IsNormalized::Yes => true,
        IsNormalized::No => false,
        IsNormalized::Maybe => same(text, Decompositions::new_compatible(text)),
    }
}
