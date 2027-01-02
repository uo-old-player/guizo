// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The default allocator, as Guizo takes it.

use crate::{Counting, note_freed, note_new};
use std::alloc::{AllocError, Allocator, Heap};

// SAFETY: every call goes to the default allocator as it came, and so does its answer. The counting between them does
// not allocate, and does not touch the memory.
unsafe impl Allocator for Counting {
    fn allocate(&self, size: usize, align: usize) -> Result<*mut u8, AllocError> {
        note_new(size, 0);
        Heap.allocate(size, align)
    }

    fn allocate_zeroed(&self, size: usize, align: usize) -> Result<*mut u8, AllocError> {
        note_new(size, 0);
        Heap.allocate_zeroed(size, align)
    }

    unsafe fn reallocate(
        &self,
        at: *mut u8,
        size: usize,
        new_size: usize,
        align: usize,
    ) -> Result<*mut u8, AllocError> {
        note_new(new_size, size);
        // SAFETY: `at` came from this allocator, which is the default one, with this size and alignment.
        unsafe { Heap.reallocate(at, size, new_size, align) }
    }

    unsafe fn deallocate(&self, at: *mut u8, size: usize, align: usize) {
        note_freed(size);
        // SAFETY: as for `reallocate`.
        unsafe { Heap.deallocate(at, size, align) }
    }
}
