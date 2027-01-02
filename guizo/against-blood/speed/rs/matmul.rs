// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Multiplies two 1000 by 1000 matrices of f64, row by row. Prints the bits of a sum.
fn make(n: usize, seed: u64) -> Vec<f64> {
    let mut x = seed;
    let mut m: Vec<f64> = Vec::with_capacity(n * n);
    for _ in 0..n * n {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        m.push(((x >> 44) as f64) / 1048576.0);
    }
    m
}

fn add_row(to: &mut [f64], from: &[f64], f: f64, n: usize) {
    for j in 0..n {
        to[j] += f * from[j];
    }
}

fn multiply(a: &[f64], b: &[f64], c: &mut [f64], n: usize) {
    for i in 0..n {
        for k in 0..n {
            let f = a[i * n + k];
            add_row(&mut c[i * n..i * n + n], &b[k * n..k * n + n], f, n);
        }
    }
}

fn main() {
    let n = 1000usize;
    let a = make(n, 88172645463325252);
    let b = make(n, 1234567890123456789);
    let mut c = vec![0.0f64; n * n];
    multiply(&a, &b, &mut c, n);
    let mut sum = 0.0f64;
    for i in 0..n * n {
        sum += c[i];
    }
    println!("{}", sum.to_bits());
}
