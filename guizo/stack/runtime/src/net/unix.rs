// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project after stack/runtime/src/net.rs of Open Rattle, which does TCP in the same way:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

//! Non-blocking Unix sockets: a listener that accepts and streams that read
//! and write without blocking the thread, each waiting in the reactor.
//!
//! Each wait is cancel-safe as the same one of TCP is: see `future`.

use std::io::{self, Read, Write};
use std::net::Shutdown;
use std::os::unix::net::SocketAddr;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::task::{Poll, Waker};

use super::{raw, retry};
use crate::reactor::Interest;

/// A listening socket. A clone is the same handle.
#[derive(Clone)]
pub struct UnixListener {
    inner: Arc<std::os::unix::net::UnixListener>,
}

impl UnixListener {
    /// Binds now; binding does not block. It makes a file, which stays after the listener is dropped.
    pub fn bind(path: impl AsRef<Path>) -> io::Result<UnixListener> {
        UnixListener::from_std(std::os::unix::net::UnixListener::bind(path.as_ref())?)
    }

    /// Takes a listener that `std` made and makes it non-blocking.
    pub fn from_std(inner: std::os::unix::net::UnixListener) -> io::Result<UnixListener> {
        inner.set_nonblocking(true)?;
        Ok(UnixListener { inner: Arc::new(inner) })
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }

    /// The next connection, once one arrives.
    pub async fn accept(&self) -> io::Result<(UnixStream, SocketAddr)> {
        let (stream, peer) = retry(raw(&*self.inner), Interest::Read, || self.inner.accept()).await?;
        stream.set_nonblocking(true)?;
        Ok((UnixStream { inner: stream }, peer))
    }
}

pub struct UnixStream {
    inner: std::os::unix::net::UnixStream,
}

impl UnixStream {
    /// Connects to the socket at `path` on a helper thread, since a listener with a full queue makes `connect`
    /// wait; resolves once connected or refused.
    pub async fn connect(path: impl AsRef<Path> + Send + 'static) -> io::Result<UnixStream> {
        struct Slot {
            result: Option<io::Result<std::os::unix::net::UnixStream>>,
            waker: Option<Waker>,
        }
        let slot = Arc::new(Mutex::new(Slot { result: None, waker: None }));
        let theirs = Arc::clone(&slot);
        std::thread::Builder::new().name("runtime-connect".into()).spawn(move || {
            let result = std::os::unix::net::UnixStream::connect(path.as_ref());
            let waker = {
                let mut slot = theirs.lock().unwrap_or_else(|e| e.into_inner());
                slot.result = Some(result);
                slot.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        })?;
        let stream = std::future::poll_fn(|cx| {
            let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
            match slot.result.take() {
                Some(result) => Poll::Ready(result),
                None => {
                    slot.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await?;
        UnixStream::from_std(stream)
    }

    /// Two streams that are connected to each other.
    pub fn pair() -> io::Result<(UnixStream, UnixStream)> {
        let (one, other) = std::os::unix::net::UnixStream::pair()?;
        Ok((UnixStream::from_std(one)?, UnixStream::from_std(other)?))
    }

    /// Takes a connection that `std` made and makes it non-blocking.
    pub fn from_std(inner: std::os::unix::net::UnixStream) -> io::Result<UnixStream> {
        inner.set_nonblocking(true)?;
        Ok(UnixStream { inner })
    }

    /// Gives the connection back to `std`, blocking again, as `std` makes it.
    pub fn into_std(self) -> io::Result<std::os::unix::net::UnixStream> {
        self.inner.set_nonblocking(false)?;
        Ok(self.inner)
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.inner.local_addr()
    }

    pub fn peer_addr(&self) -> io::Result<SocketAddr> {
        self.inner.peer_addr()
    }

    /// Reads what has arrived, waiting until something has; `Ok(0)` at
    /// the end of the stream.
    pub async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        retry(raw(&self.inner), Interest::Read, || (&self.inner).read(buffer)).await
    }

    /// Fills `buffer`, or fails with `UnexpectedEof`.
    pub async fn read_exact(&self, mut buffer: &mut [u8]) -> io::Result<()> {
        while !buffer.is_empty() {
            match self.read(buffer).await? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                n => buffer = &mut buffer[n..],
            }
        }
        Ok(())
    }

    /// Reads until the end of the stream.
    pub async fn read_to_end(&self, out: &mut Vec<u8>) -> io::Result<usize> {
        let start = out.len();
        let mut buffer = [0; 8192];
        loop {
            match self.read(&mut buffer).await? {
                0 => return Ok(out.len() - start),
                n => out.extend_from_slice(&buffer[..n]),
            }
        }
    }

    /// Writes what the socket takes now, waiting until it takes something.
    pub async fn write(&self, bytes: &[u8]) -> io::Result<usize> {
        retry(raw(&self.inner), Interest::Write, || (&self.inner).write(bytes)).await
    }

    /// Writes all of `bytes`.
    pub async fn write_all(&self, mut bytes: &[u8]) -> io::Result<()> {
        while !bytes.is_empty() {
            match self.write(bytes).await? {
                0 => return Err(io::ErrorKind::WriteZero.into()),
                n => bytes = &bytes[n..],
            }
        }
        Ok(())
    }

    /// Shuts down reading, writing or both; does not block.
    pub fn shutdown(&self, how: Shutdown) -> io::Result<()> {
        self.inner.shutdown(how)
    }
}
