// SPDX-License-Identifier: MIT OR Apache-2.0
//
// Adapted from memmap2 0.9.12 (https://github.com/RazrFalcon/memmap2-rs, commit
// 4692b056b327aa08dace3a7e345a99e4cff77534), src/lib.rs and src/unix.rs, under MIT or Apache-2.0.
// Copyright (c) 2015 Dan Burkert, (c) 2020 Yevhenii Reizner and the contributors of memmap2.
// Modified by the Guizo project: cut down to Linux on 64 bits, with the calls of the C library declared
// here in place of the crate `libc`, and one type less of builder.

//! Files and anonymous memory mapped into the program, with `mmap` of the C library.
//!
//! [`Mmap`] is read and [`MmapMut`] is read and written. What is written to a [`MmapMut`] of a file is in the
//! file for every other reader, and [`MmapMut::flush`] waits until it is on the disk. [`MmapOptions`] takes a
//! part of a file, or a private copy.
//!
//! It calls C, so no theorem covers a program that uses it. Linux on 64 bits. Tested, not proved.

#![cfg(target_os = "linux")]

use std::fs::File;
use std::io;
use std::ops::{Deref, DerefMut};
use std::os::fd::AsRawFd;

#[cfg(test)]
mod tests;

const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const MAP_SHARED: i32 = 1;
const MAP_PRIVATE: i32 = 2;
const MAP_ANONYMOUS: i32 = 0x20;
const MS_ASYNC: i32 = 1;
const MS_SYNC: i32 = 4;
/// `_SC_PAGESIZE` of glibc.
const SC_PAGESIZE: i32 = 30;

unsafe extern "C" {
    fn mmap(address: usize, length: usize, protection: i32, flags: i32, descriptor: i32, offset: i64) -> *mut u8;
    fn munmap(address: *mut u8, length: usize) -> i32;
    fn msync(address: *mut u8, length: usize, flags: i32) -> i32;
    fn mprotect(address: *mut u8, length: usize, protection: i32) -> i32;
    fn sysconf(name: i32) -> i64;
    fn __errno_location() -> *mut i32;
}

fn last_error() -> io::Error {
    // SAFETY: the C library gives the address of the error number of this thread, which lives as long as it.
    io::Error::from_raw_os_error(unsafe { *__errno_location() })
}

fn page_size() -> usize {
    // SAFETY: the call takes a number and touches no memory of the program.
    unsafe { sysconf(SC_PAGESIZE) as usize }
}

// A mapping: `length` bytes from `start`, which may stand after the start of its first page.
struct Inner {
    start: *mut u8,
    length: usize,
}

impl Inner {
    fn new(length: usize, protection: i32, flags: i32, descriptor: i32, offset: u64) -> io::Result<Inner> {
        let page = page_size();
        let alignment = (offset % page as u64) as usize;
        // A slice is at most `isize::MAX` long, and so is an offset of a file.
        if length > isize::MAX as usize - alignment || offset > i64::MAX as u64 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "the mapping is too long"));
        }
        // `mmap` refuses a length of zero. An empty mapping takes one byte and shows none.
        let whole = if length + alignment == 0 { 1 } else { length + alignment };
        // SAFETY: with no address asked for, a new mapping changes no memory that the program has.
        let base = unsafe { mmap(0, whole, protection, flags, descriptor, (offset - alignment as u64) as i64) };
        if base as usize == usize::MAX {
            return Err(last_error());
        }
        // SAFETY: the mapping has `whole` bytes, and `alignment` is less than that or zero.
        let start = unsafe { base.add(alignment) };
        Ok(Inner { start, length })
    }

    // The first page of the mapping, and how many bytes from it are mapped.
    fn pages(&self) -> (*mut u8, usize) {
        let alignment = self.start as usize % page_size();
        // SAFETY: `start` stands `alignment` bytes after the start of the mapping that `new` made.
        let base = unsafe { self.start.sub(alignment) };
        let whole = self.length + alignment;
        (base, if whole == 0 { 1 } else { whole })
    }

    fn sync(&self, offset: usize, length: usize, flags: i32) -> io::Result<()> {
        if offset > self.length || length > self.length - offset {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "a range outside the mapping"));
        }
        let alignment = (self.start as usize + offset) % page_size();
        // SAFETY: the range was checked, and rounding its start down to a page stays in the mapping.
        let answer = unsafe { msync(self.start.add(offset).sub(alignment), length + alignment, flags) };
        if answer == 0 { Ok(()) } else { Err(last_error()) }
    }

    fn protect(&mut self, protection: i32) -> io::Result<()> {
        let (base, whole) = self.pages();
        // SAFETY: these are the pages of this mapping, and `&mut self` says that nothing borrows them.
        let answer = unsafe { mprotect(base, whole, protection) };
        if answer == 0 { Ok(()) } else { Err(last_error()) }
    }

    fn bytes(&self) -> &[u8] {
        // SAFETY: the mapping can be read for `length` bytes while `self` lives. Who maps a file says that
        // nothing else changes it.
        unsafe { std::slice::from_raw_parts(self.start as *const u8, self.length) }
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        let (base, whole) = self.pages();
        // SAFETY: the pages are those of this mapping, and nothing can reach them after this.
        unsafe { munmap(base, whole) };
    }
}

/// Which part of a file to map, or how much memory.
#[derive(Clone, Copy, Debug, Default)]
pub struct MmapOptions {
    offset: u64,
    length: Option<usize>,
}

impl MmapOptions {
    pub fn new() -> MmapOptions {
        MmapOptions { offset: 0, length: None }
    }

    /// Where in the file the mapping starts. It need not be at the start of a page.
    pub fn offset(mut self, offset: u64) -> MmapOptions {
        self.offset = offset;
        self
    }

    /// How many bytes. Without it, those of the file after the offset.
    pub fn len(mut self, length: usize) -> MmapOptions {
        self.length = Some(length);
        self
    }

    fn of_file(&self, file: &File, protection: i32, flags: i32) -> io::Result<Inner> {
        let length = match self.length {
            Some(length) => length,
            None => {
                let size = file.metadata()?.len();
                if size < self.offset {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "an offset after the end of the file"));
                }
                (size - self.offset) as usize
            }
        };
        Inner::new(length, protection, flags, file.as_raw_fd(), self.offset)
    }

    /// Maps the file to be read.
    ///
    /// # Safety
    ///
    /// Nothing may change or cut the file while the mapping lives: the bytes of a `&[u8]` would change.
    pub unsafe fn map(&self, file: &File) -> io::Result<Mmap> {
        Ok(Mmap { inner: self.of_file(file, PROT_READ, MAP_SHARED)? })
    }

    /// Maps the file to be read and written. It has to be open for both.
    ///
    /// # Safety
    ///
    /// As [`map`](MmapOptions::map): nothing else may change or cut the file while the mapping lives.
    pub unsafe fn map_mut(&self, file: &File) -> io::Result<MmapMut> {
        Ok(MmapMut { inner: self.of_file(file, PROT_READ | PROT_WRITE, MAP_SHARED)? })
    }

    /// Maps a private copy of the file: what is written stays in this program.
    ///
    /// # Safety
    ///
    /// As [`map`](MmapOptions::map): nothing else may change or cut the file while the mapping lives.
    pub unsafe fn map_copy(&self, file: &File) -> io::Result<MmapMut> {
        Ok(MmapMut { inner: self.of_file(file, PROT_READ | PROT_WRITE, MAP_PRIVATE)? })
    }

    /// New memory of zeros, with no file. It takes the length that was asked for.
    pub fn map_anon(&self) -> io::Result<MmapMut> {
        let length = self.length.unwrap_or(0);
        let inner = Inner::new(length, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0)?;
        Ok(MmapMut { inner })
    }
}

/// A mapping that is read.
pub struct Mmap {
    inner: Inner,
}

impl Mmap {
    /// Maps the whole file to be read.
    ///
    /// # Safety
    ///
    /// Nothing may change or cut the file while the mapping lives.
    pub unsafe fn map(file: &File) -> io::Result<Mmap> {
        // SAFETY: the caller keeps the promise of this function, which is that of the one called.
        unsafe { MmapOptions::new().map(file) }
    }

    /// The same pages, which can then be written. The file has to have been open for writing.
    pub fn make_mut(mut self) -> io::Result<MmapMut> {
        self.inner.protect(PROT_READ | PROT_WRITE)?;
        Ok(MmapMut { inner: self.inner })
    }
}

impl Deref for Mmap {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.inner.bytes()
    }
}

/// A mapping that is read and written.
pub struct MmapMut {
    inner: Inner,
}

impl MmapMut {
    /// Maps the whole file to be read and written.
    ///
    /// # Safety
    ///
    /// Nothing else may change or cut the file while the mapping lives.
    pub unsafe fn map_mut(file: &File) -> io::Result<MmapMut> {
        // SAFETY: the caller keeps the promise of this function, which is that of the one called.
        unsafe { MmapOptions::new().map_mut(file) }
    }

    /// New memory of zeros, with no file.
    pub fn map_anon(length: usize) -> io::Result<MmapMut> {
        MmapOptions::new().len(length).map_anon()
    }

    /// Waits until what was written is in the file on the disk.
    pub fn flush(&self) -> io::Result<()> {
        self.inner.sync(0, self.inner.length, MS_SYNC)
    }

    /// Asks for what was written to go to the disk, and does not wait.
    pub fn flush_async(&self) -> io::Result<()> {
        self.inner.sync(0, self.inner.length, MS_ASYNC)
    }

    /// [`flush`](MmapMut::flush) for a part of the mapping.
    pub fn flush_range(&self, offset: usize, length: usize) -> io::Result<()> {
        self.inner.sync(offset, length, MS_SYNC)
    }

    /// The same pages, which can then only be read.
    pub fn make_read_only(mut self) -> io::Result<Mmap> {
        self.inner.protect(PROT_READ)?;
        Ok(Mmap { inner: self.inner })
    }
}

impl Deref for MmapMut {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.inner.bytes()
    }
}

impl DerefMut for MmapMut {
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: the mapping can be written for `length` bytes, and `&mut self` makes this the only borrow.
        unsafe { std::slice::from_raw_parts_mut(self.inner.start, self.inner.length) }
    }
}
