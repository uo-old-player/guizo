// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! The faces of the window: glyphs made from a TrueType font of the computer when the program starts, or from the 8 by
//! 8 points of `bits.rs` when it has none.
//!
//! A font is a file that this program did not write. Every place in it is checked before it is read, and a glyph that
//! is broken is an empty one. Hinting, kerning, ligatures and fonts with cubic outlines (`.otf`) are left out.

use crate::bits::GLYPHS;
use crate::raster_line::Cover;
use crate::rpui::text::{Face, FontWeight, Fonts, Glyph};
use std::path::{Path, PathBuf};

/// The sizes that text can have, in pixels. Another one gets the nearest.
pub const SIZES: [u16; 8] = [12, 14, 16, 18, 20, 24, 28, 32];

/// The letters that a face has, in order: Latin, Greek, Cyrillic, and some signs.
const RANGES: [(u32, u32); 9] = [
    (0x20, 0x7e),
    (0xa0, 0x17f),
    (0x384, 0x3ce),
    (0x400, 0x45f),
    (0x2010, 0x2026),
    (0x20ac, 0x20ac),
    (0x2190, 0x2193),
    (0x25b2, 0x25cf),
    (0x2713, 0x2717),
];

/// No glyph is larger than this on a side, whatever the font says.
const LARGEST: f32 = 256.0;

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    let bytes = data.get(at..at.checked_add(2)?)?;
    Some(u16::from_be_bytes([bytes[0], bytes[1]]))
}

fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    Some(u16_at(data, at)? as i16)
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// A TrueType font. Its tables are slices of the file.
pub struct TrueType<'a> {
    glyf: &'a [u8],
    loca: &'a [u8],
    hmtx: &'a [u8],
    /// The table of a subtable of `cmap`, and its format, which is 4 or 12.
    cmap: (&'a [u8], u16),
    long_loca: bool,
    units: f32,
    ascent: f32,
    descent: f32,
    widths: u16,
}

/// A point of an outline, in the units of the font, and whether the line goes through it.
#[derive(Clone, Copy)]
struct Dot {
    x: f32,
    y: f32,
    on: bool,
}

impl<'a> TrueType<'a> {
    pub fn read(file: &'a [u8]) -> Option<TrueType<'a>> {
        // `OTTO` has cubic outlines, and `ttcf` is a file of many fonts.
        if !matches!(u32_at(file, 0)?, 0x0001_0000 | 0x7472_7565) {
            return None;
        }
        let count = u16_at(file, 4)? as usize;
        let table = |name: &[u8; 4]| {
            (0..count).find_map(|i| {
                let entry = file.get(12 + 16 * i..28 + 16 * i)?;
                if &entry[..4] != name {
                    return None;
                }
                let (at, length) = (u32_at(entry, 8)? as usize, u32_at(entry, 12)? as usize);
                file.get(at..at.checked_add(length)?)
            })
        };
        let (head, hhea) = (table(b"head")?, table(b"hhea")?);
        let units = u16_at(head, 18)?;
        if units == 0 {
            return None;
        }
        Some(TrueType {
            glyf: table(b"glyf")?,
            loca: table(b"loca")?,
            hmtx: table(b"hmtx")?,
            cmap: letters(table(b"cmap")?)?,
            long_loca: i16_at(head, 50)? != 0,
            units: units as f32,
            ascent: i16_at(hhea, 4)? as f32,
            descent: -(i16_at(hhea, 6)? as f32),
            widths: u16_at(hhea, 34)?,
        })
    }

    /// The number of the glyph of a letter. Zero is the one for a letter that the font lacks.
    fn index(&self, letter: u32) -> Option<u16> {
        let (map, format) = self.cmap;
        if format == 12 {
            let groups = u32_at(map, 12)? as usize;
            for i in 0..groups {
                let at = 16 + 12 * i;
                let (first, last) = (u32_at(map, at)?, u32_at(map, at + 4)?);
                if (first..=last).contains(&letter) {
                    return u16::try_from(u32_at(map, at + 8)?.checked_add(letter - first)?).ok();
                }
            }
            return None;
        }
        let letter = u16::try_from(letter).ok()?;
        let twice = u16_at(map, 6)? as usize;
        for i in 0..twice / 2 {
            let end = 14 + 2 * i;
            if letter > u16_at(map, end)? {
                continue;
            }
            let start = u16_at(map, end + twice + 2)?;
            if letter < start {
                return None;
            }
            let delta = u16_at(map, end + 2 * twice + 2)?;
            let place = end + 3 * twice + 2;
            let offset = u16_at(map, place)? as usize;
            if offset == 0 {
                return Some(letter.wrapping_add(delta));
            }
            let glyph = u16_at(map, place + offset + 2 * (letter - start) as usize)?;
            return if glyph == 0 { None } else { Some(glyph.wrapping_add(delta)) };
        }
        None
    }

    fn advance(&self, glyph: u16) -> f32 {
        let at = glyph.min(self.widths.saturating_sub(1)) as usize * 4;
        u16_at(self.hmtx, at).unwrap_or(0) as f32
    }

    /// Adds the contours of a glyph. One that is made of others goes down a few levels, and no further.
    fn outline(&self, glyph: u16, depth: u32, out: &mut Vec<Vec<Dot>>) -> Option<()> {
        let glyph = glyph as usize;
        let (start, end) = if self.long_loca {
            (u32_at(self.loca, 4 * glyph)? as usize, u32_at(self.loca, 4 * glyph + 4)? as usize)
        } else {
            (2 * u16_at(self.loca, 2 * glyph)? as usize, 2 * u16_at(self.loca, 2 * glyph + 2)? as usize)
        };
        if start == end {
            return Some(());
        }
        let data = self.glyf.get(start..end)?;
        let contours = i16_at(data, 0)?;
        if contours >= 0 { simple(data, contours as usize, out) } else { self.parts(data, depth, out) }
    }

    fn parts(&self, data: &[u8], depth: u32, out: &mut Vec<Vec<Dot>>) -> Option<()> {
        let mut at = 10;
        loop {
            let (flags, glyph) = (u16_at(data, at)?, u16_at(data, at + 2)?);
            at += 4;
            let (dx, dy) = if flags & 1 != 0 {
                at += 4;
                (i16_at(data, at - 4)?, i16_at(data, at - 2)?)
            } else {
                at += 2;
                (*data.get(at - 2)? as i8 as i16, *data.get(at - 1)? as i8 as i16)
            };
            // Without this flag they are the numbers of two points to join, which no common font uses.
            let (dx, dy) = if flags & 2 != 0 { (dx as f32, dy as f32) } else { (0.0, 0.0) };
            let scale = |out: &mut usize| {
                let number = i16_at(data, *out)? as f32 / 16384.0;
                *out += 2;
                Some(number)
            };
            let (mut a, mut b, mut c, mut d) = (1.0, 0.0, 0.0, 1.0);
            if flags & 0x8 != 0 {
                a = scale(&mut at)?;
                d = a;
            } else if flags & 0x40 != 0 {
                a = scale(&mut at)?;
                d = scale(&mut at)?;
            } else if flags & 0x80 != 0 {
                a = scale(&mut at)?;
                b = scale(&mut at)?;
                c = scale(&mut at)?;
                d = scale(&mut at)?;
            }
            // A letter with its accents has two or three parts. The limits stop a font that names itself.
            if depth > 0 && out.len() < 256 {
                let first = out.len();
                self.outline(glyph, depth - 1, out)?;
                for dot in out[first..].iter_mut().flatten() {
                    (dot.x, dot.y) = (a * dot.x + c * dot.y + dx, b * dot.x + d * dot.y + dy);
                }
            }
            if flags & 0x20 == 0 {
                return Some(());
            }
        }
    }

    /// One face: every letter of `RANGES` that the font has, at this size.
    fn face(&self, size: u16, weight: FontWeight, coverage: &mut Vec<u8>) -> Face {
        let scale = size as f32 / self.units;
        let ascent = (self.ascent * scale).ceil().clamp(0.0, LARGEST);
        let mut glyphs = Vec::new();
        for letter in RANGES.iter().flat_map(|(first, last)| *first..=*last) {
            let index = self.index(letter);
            // The faces find a letter of ASCII by its place, so each of those is there.
            if index.is_none() && letter > 0x7e {
                continue;
            }
            let index = index.unwrap_or(0);
            let mut contours = Vec::new();
            if self.outline(index, 5, &mut contours).is_none() {
                contours.clear();
            }
            glyphs.push(glyph(letter, self.advance(index) * scale, &contours, scale, ascent, coverage));
        }
        let descent = (self.descent * scale).ceil().clamp(0.0, LARGEST);
        Face { size, weight, ascent: ascent as u16, descent: descent as u16, glyphs }
    }
}

/// The subtable of `cmap` that goes from Unicode to glyphs, with its format.
fn letters(cmap: &[u8]) -> Option<(&[u8], u16)> {
    let count = u16_at(cmap, 2)? as usize;
    let mut found = None;
    for i in 0..count {
        let entry = cmap.get(4 + 8 * i..12 + 8 * i)?;
        let platform = (u16_at(entry, 0)?, u16_at(entry, 2)?);
        let map = cmap.get(u32_at(entry, 4)? as usize..)?;
        match (platform, u16_at(map, 0)?) {
            ((0, _) | (3, 10), 12) => return Some((map, 12)),
            ((0, _) | (3, 1), 4) => found = Some((map, 4)),
            _ => {}
        }
    }
    found
}

/// Reads the contours of a glyph that is not made of others.
fn simple(data: &[u8], contours: usize, out: &mut Vec<Vec<Dot>>) -> Option<()> {
    let mut ends = Vec::new();
    for i in 0..contours {
        ends.push(u16_at(data, 10 + 2 * i)? as usize);
    }
    let Some(count) = ends.last().map(|last| last + 1) else {
        return Some(());
    };
    let mut at = 10 + 2 * contours;
    at += 2 + u16_at(data, at)? as usize;
    let mut flags = Vec::new();
    while flags.len() < count {
        let flag = *data.get(at)?;
        at += 1;
        let mut times = 1;
        if flag & 8 != 0 {
            times += *data.get(at)? as usize;
            at += 1;
        }
        for _ in 0..times {
            flags.push(flag);
        }
    }
    let mut numbers = |short: u8, same: u8| {
        let mut number = 0i32;
        let mut all = Vec::new();
        for flag in &flags[..count] {
            if flag & short != 0 {
                let step = *data.get(at)? as i32;
                at += 1;
                number += if flag & same != 0 { step } else { -step };
            } else if flag & same == 0 {
                number += i16_at(data, at)? as i32;
                at += 2;
            }
            all.push(number as f32);
        }
        Some(all)
    };
    let (xs, ys) = (numbers(2, 16)?, numbers(4, 32)?);
    let mut first = 0;
    for end in ends {
        let dots = (first..=end).map(|i| Some(Dot { x: *xs.get(i)?, y: *ys.get(i)?, on: flags.get(i)? & 1 != 0 }));
        out.push(dots.collect::<Option<Vec<Dot>>>()?);
        first = end + 1;
    }
    Some(())
}

fn between(a: Dot, b: Dot) -> Dot {
    Dot { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0, on: true }
}

/// Paints the contours of one glyph and adds what they cover.
fn glyph(code: u32, advance: f32, contours: &[Vec<Dot>], scale: f32, ascent: f32, coverage: &mut Vec<u8>) -> Glyph {
    let advance = (advance * 4.0).round().clamp(0.0, 4.0 * LARGEST) as u16;
    let empty = Glyph { code, advance, left: 0, top: 0, width: 0, height: 0, offset: coverage.len() };
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for dot in contours.iter().flatten() {
        low = (low.0.min(dot.x * scale), low.1.min(-dot.y * scale));
        high = (high.0.max(dot.x * scale), high.1.max(-dot.y * scale));
    }
    let (left, top) = (low.0.floor(), low.1.floor());
    let (width, height) = (high.0.ceil() - left, high.1.ceil() - top);
    if !(width > 0.0 && height > 0.0 && width <= LARGEST && height <= LARGEST && left.abs() <= LARGEST && top.abs() <= LARGEST) {
        return empty;
    }
    let mut cover = Cover::new(width as usize, height as usize);
    let place = |dot: Dot| (dot.x * scale - left, -dot.y * scale - top);
    for dots in contours.iter().filter(|dots| dots.len() > 1) {
        // The first point that the line goes through, which may lie between two that it doesn't.
        let last = dots[dots.len() - 1];
        let start = if dots[0].on { dots[0] } else if last.on { last } else { between(dots[0], last) };
        let (mut from, mut bend) = (start, None);
        for dot in dots.iter().copied().chain([Dot { on: true, ..start }]) {
            match (bend, dot.on) {
                (None, true) => {
                    cover.line(place(from), place(dot));
                    from = dot;
                }
                (None, false) => bend = Some(dot),
                (Some(by), on) => {
                    let to = if on { dot } else { between(by, dot) };
                    cover.curve(place(from), place(by), place(to));
                    from = to;
                    bend = if on { None } else { Some(dot) };
                }
            }
        }
    }
    cover.finish(coverage);
    Glyph { left: left as i16, top: (ascent + top) as i16, width: width as u16, height: height as u16, ..empty }
}

/// A face of the letters of 8 by 8 points. A point is a square of the size's eighth, and a bold one is wider.
fn plain(size: u16, weight: FontWeight, coverage: &mut Vec<u8>) -> Face {
    let point = size as f32 / 8.0;
    let mut glyphs = Vec::new();
    for (letter, rows) in (0x20..=0x7eu32).chain(0xa0..=0xff).zip(GLYPHS) {
        let mut contours = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                if rows >> (8 * y + x) & 1 == 0 {
                    continue;
                }
                let (left, top) = (x as f32, 7.0 - y as f32);
                let right = left + if weight == FontWeight::Bold { 1.4 } else { 1.0 };
                let corner = |x: f32, y: f32| Dot { x, y, on: true };
                contours.push(vec![corner(left, top), corner(right, top), corner(right, top - 1.0), corner(left, top - 1.0)]);
            }
        }
        glyphs.push(glyph(letter, size as f32, &contours, point, 7.0 * point, coverage));
    }
    Face { size, weight, ascent: (7.0 * point).ceil() as u16, descent: point.ceil() as u16, glyphs }
}

impl Fonts {
    /// The letters of 8 by 8 points, which look the same on every computer.
    pub fn plain() -> Fonts {
        let mut coverage = Vec::new();
        let mut faces = Vec::new();
        for size in SIZES {
            for weight in [FontWeight::Regular, FontWeight::Bold] {
                faces.push(plain(size, weight, &mut coverage));
            }
        }
        Fonts { faces, coverage }
    }

    /// The faces of these two font files, or `None` if one of them cannot be read.
    pub fn read(regular: &[u8], bold: &[u8]) -> Option<Fonts> {
        let mut coverage = Vec::new();
        let mut faces = Vec::new();
        let (regular, bold) = (TrueType::read(regular)?, TrueType::read(bold)?);
        for size in SIZES {
            faces.push(regular.face(size, FontWeight::Regular, &mut coverage));
            faces.push(bold.face(size, FontWeight::Bold, &mut coverage));
        }
        Some(Fonts { faces, coverage })
    }

    /// The font that `UI_WINDOW_FONT` names, or a common one of this computer, or else the plain letters.
    pub fn of_the_computer() -> Fonts {
        found().and_then(|(regular, bold)| Fonts::read(&regular, &bold)).unwrap_or_else(Fonts::plain)
    }
}

/// A regular font and its bold one, by the names that Linux distributions give them, the preferred one first.
const NAMES: [(&str, &str); 8] = [
    ("Inter-Regular.ttf", "Inter-Bold.ttf"),
    ("NotoSans-Regular.ttf", "NotoSans-Bold.ttf"),
    ("Roboto-Regular.ttf", "Roboto-Bold.ttf"),
    ("DejaVuSans.ttf", "DejaVuSans-Bold.ttf"),
    ("LiberationSans-Regular.ttf", "LiberationSans-Bold.ttf"),
    ("Ubuntu-R.ttf", "Ubuntu-B.ttf"),
    ("OpenSans-Regular.ttf", "OpenSans-Bold.ttf"),
    ("FreeSans.ttf", "FreeSansBold.ttf"),
];

fn found() -> Option<(Vec<u8>, Vec<u8>)> {
    if let Some(file) = std::env::var_os("UI_WINDOW_FONT") {
        let font = std::fs::read(file).ok()?;
        return Some((font.clone(), font));
    }
    let mut folders = vec![PathBuf::from("/usr/share/fonts"), PathBuf::from("/usr/local/share/fonts")];
    if let Some(home) = std::env::var_os("HOME") {
        folders.push(Path::new(&home).join(".local/share/fonts"));
        folders.push(Path::new(&home).join(".fonts"));
    }
    let mut files = Vec::new();
    for folder in &folders {
        list(folder, 6, &mut files);
    }
    let named = |name: &str| files.iter().find(|file| file.file_name().is_some_and(|it| it == name));
    let (regular, bold) = NAMES.iter().find_map(|(regular, bold)| {
        let regular = named(regular)?;
        Some((regular, named(bold).unwrap_or(regular)))
    })?;
    Some((std::fs::read(regular).ok()?, std::fs::read(bold).ok()?))
}

fn list(folder: &Path, depth: u32, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|it| it == "ttf") {
            files.push(path);
        } else if depth > 0 && path.is_dir() {
            list(&path, depth - 1, files);
        }
    }
}
