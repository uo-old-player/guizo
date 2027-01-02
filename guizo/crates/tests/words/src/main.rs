// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The functions of `libc` that take any number of arguments, and the number of the last error.

use std::ffi::CString;
use std::io::Error;

use libc::{F_GETFL, F_SETFL, O_CREAT, O_NONBLOCK, O_RDWR, O_TRUNC, c_int, fcntl};

fn main() {
    let path = CString::new(format!("/tmp/guizo-words-{}", unsafe { libc::getpid() })).unwrap();
    unsafe {
        println!("{}", libc::syscall(libc::SYS_getpid) == libc::getpid() as i64);
        let file = libc::open(path.as_ptr(), O_CREAT | O_RDWR | O_TRUNC, 0o640);
        println!("{}", file >= 0);
        println!("{}", libc::syscall(libc::SYS_write, file, c"hello".as_ptr(), 5usize));

        let mut about: libc::stat = std::mem::zeroed();
        println!("{} {} {:o}", libc::fstat(file, &mut about), about.st_size, about.st_mode & 0o700);
        let flags = fcntl(file, F_GETFL);
        println!("{} {}", flags & O_NONBLOCK, fcntl(file, F_SETFL, flags | O_NONBLOCK));
        println!("{}", libc::fcntl(file, F_GETFL) & O_NONBLOCK == O_NONBLOCK);

        // What waits to be read of a pipe comes back through a reference.
        let mut ends = [0; 2];
        println!("{}", libc::pipe(ends.as_mut_ptr()));
        println!("{}", libc::write(ends[1], c"seven".as_ptr().cast(), 5));
        let mut waiting: c_int = 0;
        println!("{} {waiting}", libc::ioctl(ends[0], libc::FIONREAD, &mut waiting));
        println!("{waiting}");

        println!("{}", libc::open(c"/nowhere/at/all".as_ptr(), O_RDWR));
        let why = Error::last_os_error();
        println!("{:?} {why}", why.kind());
        println!("{}", libc::fcntl(-1, F_GETFL));
        println!("{:?}", std::io::Error::last_os_error().raw_os_error());
        println!("{}", libc::unlink(path.as_ptr()));
    }
}
