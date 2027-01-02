// Copyright 2026 the RPUI authors
// SPDX-License-Identifier: Apache-2.0
//
// From RPUI (https://github.com/avias8/rpui), crates/rpui/src/text.rt, commit
// ae40c408f9b067586773701397634d4dff2b9502, under Apache-2.0.
// Modified by the Guizo project: the file is `.rs`, it is a module of `rpui`, and `font.rs` makes
// the faces when the program starts, so none is read from an atlas.

//! Text: the glyphs of each face, with face selection, measuring and line
//! wrapping. `font.rs` makes the faces.

use crate::rpui::num::int_f32;

/// One glyph. `advance` is in quarter pixels. `left` and `top` place the
/// coverage box relative to the pen and the line's top, and `offset` is where
/// its coverage bytes start in the atlas.
pub struct Glyph {
    pub code: u32,
    pub advance: u16,
    pub left: i16,
    pub top: i16,
    pub width: u16,
    pub height: u16,
    pub offset: usize,
}

pub struct Face {
    pub size: u16,
    pub weight: FontWeight,
    pub ascent: u16,
    pub descent: u16,
    /// Printable ASCII from ' ' to '~', then any others by code point.
    pub glyphs: Vec<Glyph>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FontWeight {
    Regular,
    Medium,
    Semibold,
    Bold,
}

fn weight_rank(weight: FontWeight) -> i32 {
    match weight {
        FontWeight::Regular => 0,
        FontWeight::Medium => 1,
        FontWeight::Semibold => 2,
        FontWeight::Bold => 3,
    }
}

/// Every face of the atlas, and one buffer of their coverage bytes.
pub struct Fonts {
    pub faces: Vec<Face>,
    pub coverage: Vec<u8>,
}

impl Fonts {
    /// The face nearest to a size, and then to a weight.
    pub fn select(&self, size: f32, weight: FontWeight) -> usize {
        let mut best = 0;
        let mut best_score = 1.0e9f32;
        let mut i = 0;
        while i < self.faces.len() {
            let face = &self.faces[i];
            let size_gap = int_f32(face.size as i64) - size;
            let size_gap = if size_gap < 0.0 { -size_gap } else { size_gap };
            let weight_gap = weight_rank(face.weight) - weight_rank(weight);
            let weight_gap = if weight_gap < 0 { -weight_gap } else { weight_gap };
            let score = size_gap * 10.0 + int_f32(weight_gap as i64);
            if score < best_score {
                best = i;
                best_score = score;
            }
            i += 1;
        }
        best
    }

    pub fn face(&self, index: usize) -> &Face {
        &self.faces[index]
    }
}

impl Face {
    pub fn glyph(&self, c: char) -> &Glyph {
        let code = c as u32;
        if code >= 32 && code < 127 {
            return &self.glyphs[(code - 32) as usize];
        }
        if let Ok(at) = self.glyphs.binary_search_by_key(&code, |glyph| glyph.code) {
            return &self.glyphs[at];
        }
        &self.glyphs[('?' as u32 - 32) as usize]
    }

    pub fn line_height(&self) -> f32 {
        int_f32((self.ascent + self.descent) as i64) * 1.15
    }

    pub fn width_of(&self, s: &str) -> f32 {
        let mut quarters: u32 = 0;
        for c in s.chars() {
            quarters += self.glyph(c).advance as u32;
        }
        int_f32(quarters as i64) / 4.0
    }

    /// Breaks text into lines no wider than `max_width`, at spaces.
    pub fn wrap(&self, s: &str, max_width: f32) -> Vec<String> {
        if self.width_of(s) <= max_width {
            return vec![s.to_string()];
        }
        let mut lines = Vec::new();
        let mut line = String::new();
        for word in s.split(' ') {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{} {}", line, word) };
            if !line.is_empty() && self.width_of(&candidate) > max_width {
                lines.push(line);
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        lines.push(line);
        lines
    }
}
