// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::process::{Command, Stdio};

fn main() {
    if std::env::args().nth(1).is_some() {
        println!("{}", sobol_burley::sample(0, sobol_burley::NUM_DIMENSIONS, 0));
        return;
    }
    println!("{} {}", sobol_burley::NUM_DIMENSIONS, sobol_burley::NUM_DIMENSION_SETS_4D);
    for seed in [0, 1, 0xdead_beef] {
        for index in [0, 1, 2, 3, 1000, 65535] {
            for dimension in [0, 1, 2, 3, 4, 17, 255] {
                print!("{:08x} ", sobol_burley::sample(index, dimension, seed).to_bits());
            }
            println!("{:?}", sobol_burley::sample_4d(index, 2, seed));
        }
    }
    // A dimension past the last one ends the program.
    let ended = Command::new(std::env::current_exe().unwrap())
        .arg("past")
        .stderr(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .unwrap();
    println!("{}", ended.success());
}
