// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Pancake flips over every permutation of 11 items. Prints the checksum and the most flips.
fn run(n: usize) -> (i64, i64) {
    let mut perm1 = [0usize; 16];
    let mut perm = [0usize; 16];
    let mut count = [0usize; 16];
    for i in 0..n {
        perm1[i] = i;
    }
    let mut most = 0i64;
    let mut checksum = 0i64;
    let mut r = n;
    let mut index = 0u64;
    loop {
        while r != 1 {
            count[r - 1] = r;
            r -= 1;
        }
        for i in 0..n {
            perm[i] = perm1[i];
        }
        let mut flips = 0i64;
        let mut k = perm[0];
        while k != 0 {
            let mut lo = 0usize;
            let mut hi = k;
            while lo < hi {
                let t = perm[lo];
                perm[lo] = perm[hi];
                perm[hi] = t;
                lo += 1;
                hi -= 1;
            }
            flips += 1;
            k = perm[0];
        }
        if flips > most {
            most = flips;
        }
        if index % 2 == 0 {
            checksum += flips;
        } else {
            checksum -= flips;
        }
        loop {
            if r == n {
                return (checksum, most);
            }
            let first = perm1[0];
            for i in 0..r {
                perm1[i] = perm1[i + 1];
            }
            perm1[r] = first;
            count[r] -= 1;
            if count[r] > 0 {
                break;
            }
            r += 1;
        }
        index += 1;
    }
}

fn main() {
    let (checksum, most) = run(11);
    println!("{} {}", checksum, most);
}
