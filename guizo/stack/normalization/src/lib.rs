// Copyright 2012-2019 The Rust Project Developers. See the COPYRIGHT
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
// Modified by the Guizo project: the functions take a `&str` in place of the trait, and the
// iterators are those of a `&str`. The stream-safe forms, the CJK variants and two other lookups
// are not here.

//! The four normalization forms of Unicode (NFC, NFD, NFKC and NFKD) of a `&str`, and whether a
//! text is in one.
//!
//! The rules are those of Unicode Standard Annex #15, and the tables are those of the version that
//! [`UNICODE_VERSION`] says. Two texts that are canonically equivalent have the same NFC and the
//! same NFD. NFKC and NFKD also fold characters that are only compatible, such as a ligature and
//! its letters, and lose what told them apart.
//!
//! Where it stops: no case folding, no stream-safe form, and no look-alike letters of other
//! scripts. A text keeps a long run of combining marks in memory until the run ends. Tested with
//! `NormalizationTest.txt`, not proved.

mod decompose;
mod lookups;
mod normalize;
mod perfect_hash;
mod quick_check;
mod recompose;
mod tables;
#[cfg(test)]
mod tests;

pub use crate::decompose::Decompositions;
pub use crate::lookups::canonical_combining_class;
pub use crate::normalize::{compose, decompose_canonical, decompose_compatible};
pub use crate::quick_check::{
    IsNormalized, is_nfc, is_nfc_quick, is_nfd, is_nfd_quick, is_nfkc, is_nfkc_quick, is_nfkd,
    is_nfkd_quick,
};
pub use crate::recompose::Recompositions;
pub use crate::tables::UNICODE_VERSION;

/// The text in Normalization Form C: decomposed, then composed.
pub fn nfc(text: &str) -> String {
    Recompositions::new_canonical(text).collect()
}

/// The text in Normalization Form D: decomposed.
pub fn nfd(text: &str) -> String {
    Decompositions::new_canonical(text).collect()
}

/// The text in Normalization Form KC: decomposed for compatibility, then composed.
pub fn nfkc(text: &str) -> String {
    Recompositions::new_compatible(text).collect()
}

/// The text in Normalization Form KD: decomposed for compatibility.
pub fn nfkd(text: &str) -> String {
    Decompositions::new_compatible(text).collect()
}
