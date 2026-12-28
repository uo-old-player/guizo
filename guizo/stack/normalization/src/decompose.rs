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
// Modified by the Guizo project: a `Vec` in place of `TinyVec`, the iterator reads a `&str`, and
// `Display` and `FusedIterator` are not here.

use std::str::Chars;

use crate::lookups::canonical_combining_class;
use crate::normalize::{decompose_canonical, decompose_compatible};

/// The characters of the decomposition of a text, one at a time.
pub struct Decompositions<'a> {
    compatible: bool,
    chars: Chars<'a>,

    // Pairs of (canonical combining class, character), in the order of the text. The buffer has up
    // to three parts: a part before `start`, which was given out; the characters from `start` to
    // `end`, which are sorted and ready; and the rest, which may still have to move when more
    // characters come.
    buffer: Vec<(u8, char)>,
    start: usize,
    end: usize,
}

impl<'a> Decompositions<'a> {
    /// The canonical decomposition of the text (NFD).
    pub fn new_canonical(text: &'a str) -> Decompositions<'a> {
        Decompositions { compatible: false, chars: text.chars(), buffer: Vec::new(), start: 0, end: 0 }
    }

    /// The compatibility decomposition of the text (NFKD).
    pub fn new_compatible(text: &'a str) -> Decompositions<'a> {
        Decompositions { compatible: true, chars: text.chars(), buffer: Vec::new(), start: 0, end: 0 }
    }

    fn push_back(&mut self, c: char) {
        let class = canonical_combining_class(c);
        if class == 0 {
            self.sort_pending();
            self.buffer.push((class, c));
            self.end = self.buffer.len();
        } else {
            self.buffer.push((class, c));
        }
    }

    fn sort_pending(&mut self) {
        // The sort is stable, so characters of one class keep the order of the text.
        let end = self.end;
        self.buffer[end..].sort_by_key(|pair| pair.0);
    }

    fn reset_buffer(&mut self) {
        let end = self.end;
        let pending = self.buffer.len() - end;
        for i in 0..pending {
            let pair = self.buffer[i + end];
            self.buffer[i] = pair;
        }
        self.buffer.truncate(pending);
        self.start = 0;
        self.end = 0;
    }
}

impl<'a> Iterator for Decompositions<'a> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        while self.end == 0 {
            match self.chars.next() {
                Some(c) => {
                    if self.compatible {
                        decompose_compatible(c, |d| self.push_back(d));
                    } else {
                        decompose_canonical(c, |d| self.push_back(d));
                    }
                }
                None => {
                    if self.buffer.is_empty() {
                        return None;
                    }
                    self.sort_pending();
                    self.end = self.buffer.len();
                }
            }
        }

        // Here `start < end`: both go back to 0 together when `start` reaches `end`.
        let (_, c) = self.buffer[self.start];
        self.start += 1;
        if self.start == self.end {
            self.reset_buffer();
        }
        Some(c)
    }
}
