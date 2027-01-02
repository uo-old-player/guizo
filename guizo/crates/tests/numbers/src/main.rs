// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use errno::{Errno, errno, set_errno};

fn main() {
    set_errno(Errno(libc::EACCES));
    let seen = errno();
    println!("{} {seen} {seen:?}", seen.0);
    for code in [0, 1, 2, 11, 104, 4000, -1] {
        println!("{}", Errno(code));
    }
    // A call that fails leaves its number.
    let done = unsafe { libc::close(-1) };
    println!("{done} {}", errno());
    let io: std::io::Error = errno().into();
    println!("{:?} {io}", io.kind());
    println!("{} {}", Errno(1) < Errno(2), Errno(3) == Errno(3));
}
