// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::ffi::{CStr, CString};

pub fn main() {
    let text = CString::new("a line of text").unwrap();
    unsafe {
        println!("{} {}", libc::getpid() > 1, libc::getppid() > 0);
        println!("{}", libc::strlen(text.as_ptr()));
        println!("{}", libc::strcmp(text.as_ptr(), text.as_ptr()));

        let mut now: libc::timespec = std::mem::zeroed();
        println!(
            "{} {}",
            libc::clock_gettime(libc::CLOCK_REALTIME, &mut now),
            now.tv_sec > 1_700_000_000
        );
        println!(
            "{} {}",
            libc::sysconf(libc::_SC_PAGESIZE),
            libc::sysconf(libc::_SC_CLK_TCK)
        );

        let mut un: libc::utsname = std::mem::zeroed();
        println!("{}", libc::uname(&mut un));
        println!(
            "{:?} {:?}",
            CStr::from_ptr(un.sysname.as_ptr()),
            CStr::from_ptr(un.machine.as_ptr())
        );

        let path = CString::new(crate::place("libc")).unwrap();
        let file = libc::fopen(path.as_ptr(), b"w\0".as_ptr() as *const libc::c_char);
        println!(
            "{} {}",
            file.is_null(),
            libc::fputs(text.as_ptr(), file) >= 0
        );
        println!("{}", libc::fclose(file));
        let mut st: libc::stat = std::mem::zeroed();
        println!(
            "{} {} {}",
            libc::stat(path.as_ptr(), &mut st),
            st.st_size,
            st.st_mode & libc::S_IFMT == libc::S_IFREG
        );
        let fd = libc::creat(path.as_ptr(), 0o600);
        println!("{} {}", fd > 2, libc::write(fd, text.as_ptr().cast(), 6));
        println!("{}", libc::close(fd));
        println!(
            "{} {}",
            libc::unlink(path.as_ptr()),
            libc::stat(path.as_ptr(), &mut st)
        );
        println!(
            "{} {} {} {}",
            *libc::__errno_location() == libc::ENOENT,
            libc::EINVAL,
            libc::PROT_READ | libc::PROT_WRITE,
            std::mem::size_of::<libc::sockaddr_in>()
        );
    }
}
