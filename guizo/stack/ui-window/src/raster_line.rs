// Copyright 2015 Google Inc. All rights reserved.
// Modifications copyright (C) 2020 Alex Butler
// SPDX-License-Identifier: Apache-2.0
//
// From ab_glyph_rasterizer 0.1.10 (https://github.com/alexheretic/ab-glyph), rasterizer/src/raster.rs, commit
// 971e5a9b337fbae3edb1ac3ac44d84351d24e8b8, under Apache-2.0. It took the code from font-rs
// (https://github.com/raphlinus/font-rs), by Raph Levien.
// Modified by the Guizo project: cubic curves and the choice of a processor's instructions were left out, points are
// pairs, and the result is bytes.
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! How much of each pixel an outline covers.

/// The outline must be closed, and lie within the grid.
pub struct Cover {
    width: usize,
    height: usize,
    /// How much the covered part changes at each pixel, from left to right.
    a: Vec<f32>,
}

type Point = (f32, f32);

fn lerp(t: f32, p0: Point, p1: Point) -> Point {
    (p0.0 + t * (p1.0 - p0.0), p0.1 + t * (p1.1 - p0.1))
}

impl Cover {
    pub fn new(width: usize, height: usize) -> Cover {
        Cover { width, height, a: vec![0.0; width * height + 4] }
    }

    fn add(&mut self, at: usize, change: f32) {
        if let Some(it) = self.a.get_mut(at) {
            *it += change;
        }
    }

    pub fn line(&mut self, p0: Point, p1: Point) {
        if (p0.1 - p1.1).abs() <= f32::EPSILON {
            return;
        }
        let (dir, p0, p1) = if p0.1 < p1.1 { (1.0, p0, p1) } else { (-1.0, p1, p0) };
        let dxdy = (p1.0 - p0.0) / (p1.1 - p0.1);
        let mut x = p0.0;
        let y0 = p0.1 as usize; // A number below 0 becomes 0.
        if p0.1 < 0.0 {
            x -= p0.1 * dxdy;
        }
        for y in y0..self.height.min(p1.1.ceil() as usize) {
            let dy = ((y + 1) as f32).min(p1.1) - (y as f32).max(p0.1);
            let xnext = x + dxdy * dy;
            let d = dy * dir;
            let (x0, x1) = if x < xnext { (x, xnext) } else { (xnext, x) };
            let x0floor = x0.floor();
            let x0i = x0floor as i32;
            let x1ceil = x1.ceil();
            let x1i = x1ceil as i32;
            let Some(start) = (y * self.width).checked_add_signed(x0i as isize) else {
                x = xnext;
                continue;
            };
            if x1i <= x0i + 1 {
                let xmf = 0.5 * (x + xnext) - x0floor;
                self.add(start, d - d * xmf);
                self.add(start + 1, d * xmf);
            } else {
                let s = (x1 - x0).recip();
                let x0f = x0 - x0floor;
                let a0 = 0.5 * s * (1.0 - x0f) * (1.0 - x0f);
                let x1f = x1 - x1ceil + 1.0;
                let am = 0.5 * s * x1f * x1f;
                self.add(start, d * a0);
                let steps = (x1i - x0i) as usize;
                if steps == 2 {
                    self.add(start + 1, d * (1.0 - a0 - am));
                } else {
                    let a1 = s * (1.5 - x0f);
                    self.add(start + 1, d * (a1 - a0));
                    for step in 2..steps - 1 {
                        self.add(start + step, d * s);
                    }
                    let a2 = a1 + (steps - 3) as f32 * s;
                    self.add(start + steps - 1, d * (1.0 - a2 - am));
                }
                self.add(start + steps, d * am);
            }
            x = xnext;
        }
    }

    /// A quadratic curve, which bends towards `p1`.
    pub fn curve(&mut self, p0: Point, p1: Point, p2: Point) {
        let devx = p0.0 - 2.0 * p1.0 + p2.0;
        let devy = p0.1 - 2.0 * p1.1 + p2.1;
        let devsq = devx * devx + devy * devy;
        if devsq < 0.333 {
            self.line(p0, p2);
            return;
        }
        let tol = 3.0;
        let n = 1 + (tol * devsq).sqrt().sqrt().floor() as usize;
        let mut p = p0;
        let nrecip = (n as f32).recip();
        let mut t = 0.0;
        for _ in 0..n - 1 {
            t += nrecip;
            let pn = lerp(t, lerp(t, p0, p1), lerp(t, p1, p2));
            self.line(p, pn);
            p = pn;
        }
        self.line(p, p2);
    }

    /// Adds one byte for each pixel, 255 where the outline covers all of it.
    pub fn finish(&self, out: &mut Vec<u8>) {
        let mut covered = 0.0f32;
        for change in &self.a[..self.width * self.height] {
            covered += change;
            out.push((covered.abs().min(1.0) * 255.0 + 0.5) as u8);
        }
    }
}
