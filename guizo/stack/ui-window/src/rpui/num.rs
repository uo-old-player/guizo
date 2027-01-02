// Copyright 2026 the RPUI authors
// SPDX-License-Identifier: Apache-2.0
//
// From RPUI (https://github.com/avias8/rpui), crates/rpui/src/num.rt, commit
// ae40c408f9b067586773701397634d4dff2b9502, under Apache-2.0.
// Modified by the Guizo project: the file is `.rs`, it is a module of `rpui`, and the
// processor's own conversions take the place of loops.

//! Number conversions and rounding.

/// The float nearest to `n`.
pub fn int_f32(n: i64) -> f32 {
    n as f32
}

pub fn usize_f32(n: usize) -> f32 {
    n as f32
}

/// The largest integer at most `v`. A NaN gives 0.
pub fn floor_i32(v: f32) -> i32 {
    v.floor() as i32
}

pub fn ceil_i32(v: f32) -> i32 {
    v.ceil() as i32
}

pub fn round_i32(v: f32) -> i32 {
    floor_i32(v + 0.5)
}

pub fn floor(v: f32) -> f32 {
    v.floor()
}

pub fn ceil(v: f32) -> f32 {
    v.ceil()
}

pub fn abs(v: f32) -> f32 {
    v.abs()
}

pub fn sqrt(v: f32) -> f32 {
    v.max(0.0).sqrt()
}

/// A channel in 0..=1 as a byte, rounded to nearest.
pub fn unit_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}
