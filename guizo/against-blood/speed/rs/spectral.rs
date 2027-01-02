// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// The spectral norm of an infinite matrix, cut at 3000 by 3000. Prints the bits of the f64.
fn a(i: u64, j: u64) -> f64 {
    1.0 / (((i + j) * (i + j + 1) / 2 + i + 1) as f64)
}

fn mul_av(v: &[f64], out: &mut [f64]) {
    for i in 0..out.len() {
        let mut sum = 0.0f64;
        for j in 0..v.len() {
            sum += a(i as u64, j as u64) * v[j];
        }
        out[i] = sum;
    }
}

fn mul_atv(v: &[f64], out: &mut [f64]) {
    for i in 0..out.len() {
        let mut sum = 0.0f64;
        for j in 0..v.len() {
            sum += a(j as u64, i as u64) * v[j];
        }
        out[i] = sum;
    }
}

fn main() {
    let n = 3000usize;
    let mut u = vec![1.0f64; n];
    let mut v = vec![0.0f64; n];
    let mut t = vec![0.0f64; n];
    for _ in 0..10u32 {
        mul_av(&u, &mut t);
        mul_atv(&t, &mut v);
        mul_av(&v, &mut t);
        mul_atv(&t, &mut u);
    }
    let mut vbv = 0.0f64;
    let mut vv = 0.0f64;
    for i in 0..n {
        vbv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    println!("{}", (vbv / vv).sqrt().to_bits());
}
