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

use crate::decompose::Decompositions;
use crate::lookups::canonical_combining_class;
use crate::normalize::compose;

#[derive(Clone, Copy)]
enum RecompositionState {
    Composing,
    Purging(usize),
    Finished(usize),
}

/// The characters of the composition of a text, one at a time.
pub struct Recompositions<'a> {
    iter: Decompositions<'a>,
    state: RecompositionState,
    buffer: Vec<char>,
    composee: Option<char>,
    last_ccc: Option<u8>,
}

impl<'a> Recompositions<'a> {
    /// The canonical composition of the text (NFC).
    pub fn new_canonical(text: &'a str) -> Recompositions<'a> {
        Recompositions::new(Decompositions::new_canonical(text))
    }

    /// The compatibility composition of the text (NFKC).
    pub fn new_compatible(text: &'a str) -> Recompositions<'a> {
        Recompositions::new(Decompositions::new_compatible(text))
    }

    fn new(iter: Decompositions<'a>) -> Recompositions<'a> {
        Recompositions {
            iter,
            state: RecompositionState::Composing,
            buffer: Vec::new(),
            composee: None,
            last_ccc: None,
        }
    }
}

impl<'a> Iterator for Recompositions<'a> {
    type Item = char;

    fn next(&mut self) -> Option<char> {
        loop {
            match self.state {
                RecompositionState::Composing => {
                    while let Some(c) = self.iter.next() {
                        let class = canonical_combining_class(c);
                        let k = match self.composee {
                            None => {
                                if class != 0 {
                                    return Some(c);
                                }
                                self.composee = Some(c);
                                continue;
                            }
                            Some(k) => k,
                        };
                        match self.last_ccc {
                            None => match compose(k, c) {
                                Some(r) => {
                                    self.composee = Some(r);
                                    continue;
                                }
                                None => {
                                    if class == 0 {
                                        self.composee = Some(c);
                                        return Some(k);
                                    }
                                    self.buffer.push(c);
                                    self.last_ccc = Some(class);
                                }
                            },
                            Some(last) => {
                                if last >= class {
                                    // `c` is blocked from the composee.
                                    if class == 0 {
                                        self.composee = Some(c);
                                        self.last_ccc = None;
                                        self.state = RecompositionState::Purging(0);
                                        return Some(k);
                                    }
                                    self.buffer.push(c);
                                    self.last_ccc = Some(class);
                                    continue;
                                }
                                match compose(k, c) {
                                    Some(r) => {
                                        self.composee = Some(r);
                                        continue;
                                    }
                                    None => {
                                        self.buffer.push(c);
                                        self.last_ccc = Some(class);
                                    }
                                }
                            }
                        }
                    }
                    self.state = RecompositionState::Finished(0);
                    if self.composee.is_some() {
                        return self.composee.take();
                    }
                }
                RecompositionState::Purging(next) => {
                    if next < self.buffer.len() {
                        self.state = RecompositionState::Purging(next + 1);
                        return Some(self.buffer[next]);
                    }
                    self.buffer.clear();
                    self.state = RecompositionState::Composing;
                }
                RecompositionState::Finished(next) => {
                    if next < self.buffer.len() {
                        self.state = RecompositionState::Finished(next + 1);
                        return Some(self.buffer[next]);
                    }
                    self.buffer.clear();
                    return self.composee.take();
                }
            }
        }
    }
}
