// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The allocator of the system, as rustc takes it.

use crate::{Counting, note_freed, note_new};
use std::alloc::{GlobalAlloc, Layout, System};

// SAFETY: every call goes to the allocator of the system as it came, and so does its answer. The counting between
// them does not allocate, and does not touch the memory.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_new(layout.size(), 0);
        // SAFETY: the caller keeps the contract of `alloc`, which is the same one.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_new(layout.size(), 0);
        // SAFETY: as above.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_new(new_size, layout.size());
        // SAFETY: `at` came from this allocator, which is that of the system, with this layout.
        unsafe { System.realloc(at, layout, new_size) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        note_freed(layout.size());
        // SAFETY: as for `realloc`.
        unsafe { System.dealloc(at, layout) }
    }
}
