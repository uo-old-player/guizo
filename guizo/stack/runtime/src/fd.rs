// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the reactor of stack/runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

//! Waiting on any descriptor that a Unix can `poll`: a Unix socket, a pipe, a
//! terminal, the descriptor of `Signals`.
//!
//! Owns: the wait. Never absorbs: reading or writing, which stays with the
//! owner of the descriptor.

use std::io;
use std::os::fd::AsRawFd;

use crate::net::ready;
use crate::reactor::{is_ready, Interest, Raw};

/// A value with a descriptor, on which tasks can wait. It owns the value, so no wait outlives the descriptor.
///
/// Give it a descriptor that doesn't block, and take `WouldBlock` as a sign to wait again. A wait ends only when the
/// system says that the descriptor is ready, so one read that follows it does not block even on a descriptor that
/// blocks, as long as nothing else took what was there.
pub struct AsyncFd<T: AsRawFd> {
    inner: T,
}

impl<T: AsRawFd> AsyncFd<T> {
    /// Takes `inner`, and leaves its flags as they are.
    pub fn new(inner: T) -> AsyncFd<T> {
        AsyncFd { inner }
    }

    pub fn get_ref(&self) -> &T {
        &self.inner
    }

    /// Gives the value back.
    pub fn into_inner(self) -> T {
        self.inner
    }

    /// Ends once a read would not block: there is something to read, or the other end is gone, or there is an
    /// error, which the read then gives. It is cancel-safe.
    pub async fn readable(&self) -> io::Result<()> {
        until_ready(self.inner.as_raw_fd(), Interest::Read).await
    }

    /// Ends once a write would not block, or would give an error. It is cancel-safe.
    pub async fn writable(&self) -> io::Result<()> {
        until_ready(self.inner.as_raw_fd(), Interest::Write).await
    }
}

/// The reactor can end a wait when something else woke the task, so each wait asks the system before it ends.
async fn until_ready(fd: Raw, interest: Interest) -> io::Result<()> {
    while !is_ready(fd, interest)? {
        ready(fd, interest).await;
    }
    Ok(())
}
