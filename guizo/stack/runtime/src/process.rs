// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

//! Programs that tasks start: `run` gives the output of one, under a limit of
//! time and a limit on its output, and `Child` has streams that tasks read and
//! write, and an end that they can wait for. Linux only.
//!
//! The end of a program is a descriptor of `pidfd_open`, which the reactor
//! waits on. `Child` of `std` gives no descriptor of its pipes under Rattle, so
//! a helper thread reads or writes each one, and wakes the task.
//!
//! No proof covers `std::process`, so a program that calls this module is
//! built with `--unproved`.

use std::io::{self, Read, Write};
use std::os::fd::{FromRawFd, OwnedFd};
use std::process::{Command, ExitStatus, Output, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use crate::fd::AsyncFd;
use crate::time::timeout;

/// A descriptor that is ready to read once the program `id` has ended. rustc's `std` has no stable call for it.
#[cfg(not(target_env = ""))]
fn pidfd(id: u32) -> io::Result<OwnedFd> {
    use std::os::raw::c_long;
    unsafe extern "C" {
        fn syscall(number: c_long, ...) -> c_long;
    }
    // `pidfd_open`, whose number is the same on x86-64 and arm64.
    const PIDFD_OPEN: c_long = 434;
    // SAFETY: `pidfd_open` takes two numbers and reads no memory of this program.
    let answer = unsafe { syscall(PIDFD_OPEN, id as c_long, 0 as c_long) };
    if answer < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call made this descriptor, and nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(answer as i32) })
}

/// The same under Rattle, whose `std` has the call.
#[cfg(target_env = "")]
fn pidfd(id: u32) -> io::Result<OwnedFd> {
    let answer = std::os::linux::pidfd_open(id, 0);
    if answer < 0 {
        return Err(io::Error::from_raw_os_error(-answer as i32));
    }
    // SAFETY: the call made this descriptor, and nothing else owns it.
    Ok(unsafe { OwnedFd::from_raw_fd(answer as i32) })
}

/// The waker of the task that waits for a helper thread.
type Waiting = Arc<Mutex<Option<Waker>>>;

fn wake(waiting: &Waiting) {
    let waker = waiting.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// The standard output or error output of a `Child`.
pub struct ChildOutput {
    /// The thread waits once one piece is here, so a program that nobody reads stops.
    pieces: Receiver<io::Result<Vec<u8>>>,
    waiting: Waiting,
    /// What a read with a short buffer left.
    piece: Vec<u8>,
    at: usize,
}

impl ChildOutput {
    fn start<R: Read + Send + 'static>(mut pipe: R) -> io::Result<ChildOutput> {
        let (sender, pieces) = sync_channel(1);
        let waiting: Waiting = Arc::new(Mutex::new(None));
        let theirs = Arc::clone(&waiting);
        std::thread::Builder::new().name("runtime-pipe".into()).spawn(move || {
            let mut buffer = [0; 8192];
            loop {
                let piece = match pipe.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => Ok(buffer[..count].to_vec()),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => Err(error),
                };
                let failed = piece.is_err();
                if sender.send(piece).is_err() || failed {
                    break;
                }
                wake(&theirs);
            }
            drop(sender);
            wake(&theirs);
        })?;
        Ok(ChildOutput { pieces, waiting, piece: Vec::new(), at: 0 })
    }

    /// The next piece that the thread read, or `None` at the end. Nothing may be left of the last one.
    fn poll_piece(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<Option<Vec<u8>>>> {
        *self.waiting.lock().unwrap_or_else(|e| e.into_inner()) = Some(cx.waker().clone());
        match self.pieces.try_recv() {
            Ok(Ok(piece)) => Poll::Ready(Ok(Some(piece))),
            Ok(Err(error)) => Poll::Ready(Err(error)),
            Err(TryRecvError::Empty) => Poll::Pending,
            Err(TryRecvError::Disconnected) => Poll::Ready(Ok(None)),
        }
    }

    /// Reads what has arrived, waiting until something has; `Ok(0)` at the end of the stream. It is cancel-safe.
    pub async fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        if self.at == self.piece.len() {
            let next = std::future::poll_fn(|cx| self.poll_piece(cx)).await?;
            match next {
                Some(piece) => {
                    self.piece = piece;
                    self.at = 0;
                }
                None => return Ok(0),
            }
        }
        let count = buffer.len().min(self.piece.len() - self.at);
        buffer[..count].copy_from_slice(&self.piece[self.at..self.at + count]);
        self.at += count;
        Ok(count)
    }

    /// Reads until the end of the stream. There is no limit: see `run`.
    pub async fn read_to_end(&mut self, out: &mut Vec<u8>) -> io::Result<usize> {
        let start = out.len();
        let mut buffer = [0; 8192];
        loop {
            match self.read(&mut buffer).await? {
                0 => return Ok(out.len() - start),
                n => out.extend_from_slice(&buffer[..n]),
            }
        }
    }
}

/// The standard input of a `Child`. Dropping it closes the stream.
pub struct ChildStdin {
    pipe: Option<std::process::ChildStdin>,
}

impl ChildStdin {
    /// Writes all of `bytes` on a helper thread. It is not cancel-safe: a call that is dropped before it ends goes
    /// on writing, and the stream closes once it has, so later calls give `BrokenPipe`.
    pub async fn write_all(&mut self, bytes: &[u8]) -> io::Result<()> {
        struct Slot {
            done: Option<(std::process::ChildStdin, io::Result<()>)>,
            waker: Option<Waker>,
        }
        let Some(mut pipe) = self.pipe.take() else {
            return Err(io::ErrorKind::BrokenPipe.into());
        };
        let bytes = bytes.to_vec();
        let slot = Arc::new(Mutex::new(Slot { done: None, waker: None }));
        let theirs = Arc::clone(&slot);
        std::thread::Builder::new().name("runtime-pipe".into()).spawn(move || {
            let result = pipe.write_all(&bytes);
            let waker = {
                let mut slot = theirs.lock().unwrap_or_else(|e| e.into_inner());
                slot.done = Some((pipe, result));
                slot.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        })?;
        let (pipe, result) = std::future::poll_fn(|cx| {
            let mut slot = slot.lock().unwrap_or_else(|e| e.into_inner());
            match slot.done.take() {
                Some(done) => Poll::Ready(done),
                None => {
                    slot.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await;
        self.pipe = Some(pipe);
        result
    }
}

/// A program that runs, with the streams that its `Command` asked to be piped.
///
/// Unlike the `Child` of `std`, dropping it kills the program and waits for its end, so that a task that is dropped
/// leaves no program and no zombie behind. The programs that it started are not killed.
pub struct Child {
    inner: std::process::Child,
    ended: AsyncFd<OwnedFd>,
    pub stdin: Option<ChildStdin>,
    pub stdout: Option<ChildOutput>,
    pub stderr: Option<ChildOutput>,
}

impl Child {
    /// Starts the program. As `spawn` of `std`, it blocks until the program has started.
    pub fn spawn(command: &mut Command) -> io::Result<Child> {
        let mut inner = command.spawn()?;
        let ended = match pidfd(inner.id()) {
            Ok(descriptor) => AsyncFd::new(descriptor),
            Err(error) => {
                let _ = inner.kill();
                let _ = inner.wait();
                return Err(error);
            }
        };
        // From here on, an error drops the child, which ends the program.
        let mut child = Child { inner, ended, stdin: None, stdout: None, stderr: None };
        child.stdin = child.inner.stdin.take().map(|pipe| ChildStdin { pipe: Some(pipe) });
        if let Some(pipe) = child.inner.stdout.take() {
            child.stdout = Some(ChildOutput::start(pipe)?);
        }
        if let Some(pipe) = child.inner.stderr.take() {
            child.stderr = Some(ChildOutput::start(pipe)?);
        }
        Ok(child)
    }

    /// The process number.
    pub fn id(&self) -> u32 {
        self.inner.id()
    }

    /// Sends `SIGKILL` to a program that still runs. It does not wait.
    pub fn kill(&mut self) -> io::Result<()> {
        self.inner.kill()
    }

    /// Closes the input, if it is still here, and waits for the end of the program. It is cancel-safe, but for the
    /// input, which stays closed. Read the outputs at the same time: a program waits while its pipe is full.
    pub async fn wait(&mut self) -> io::Result<ExitStatus> {
        drop(self.stdin.take());
        self.ended.readable().await?;
        // The program has ended, so this does not block.
        self.inner.wait()
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        // Both do nothing to a program that was already waited for.
        let _ = self.inner.kill();
        let _ = self.inner.wait();
    }
}

/// Why `run` gave no output.
#[derive(Debug)]
pub enum RunError {
    /// The limit of time passed.
    TimedOut,
    /// The limit of bytes passed.
    TooMuchOutput,
    /// The program could not be started, read or waited for.
    Io(io::Error),
}

/// Runs the program to its end, and gives its status and what it wrote. It may take `time`, and write `bytes` bytes,
/// standard output and error output together. A program that passes a limit is killed and waited for, and so is one
/// whose `run` is dropped. The programs that it started are not: while one of them holds a pipe open, `run` waits for
/// it, up to `time`.
///
/// It sets the three streams of `command`: the input is empty, and the two outputs are pipes.
pub async fn run(command: &mut Command, time: Duration, bytes: usize) -> Result<Output, RunError> {
    command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    match timeout(time, collect(command, bytes)).await {
        Ok(result) => result,
        Err(_) => Err(RunError::TimedOut),
    }
}

async fn collect(command: &mut Command, bytes: usize) -> Result<Output, RunError> {
    let mut child = Child::spawn(command).map_err(RunError::Io)?;
    let mut pipes = [child.stdout.take(), child.stderr.take()];
    let mut kept: [Vec<u8>; 2] = [Vec::new(), Vec::new()];
    let mut room = bytes;
    std::future::poll_fn(|cx| {
        let mut open = false;
        let mut got = false;
        for (pipe, into) in pipes.iter_mut().zip(kept.iter_mut()) {
            let Some(output) = pipe else { continue };
            match output.poll_piece(cx) {
                Poll::Pending => open = true,
                Poll::Ready(Ok(None)) => *pipe = None,
                Poll::Ready(Ok(Some(piece))) => {
                    if piece.len() > room {
                        return Poll::Ready(Err(RunError::TooMuchOutput));
                    }
                    room -= piece.len();
                    into.extend_from_slice(&piece);
                    open = true;
                    got = true;
                }
                Poll::Ready(Err(error)) => return Poll::Ready(Err(RunError::Io(error))),
            }
        }
        if !open {
            return Poll::Ready(Ok(()));
        }
        // One piece of each pipe in a turn, so that the clock is looked at even if a program never stops writing.
        if got {
            cx.waker().wake_by_ref();
        }
        Poll::Pending
    })
    .await?;
    let status = child.wait().await.map_err(RunError::Io)?;
    let stdout = std::mem::take(&mut kept[0]);
    let stderr = std::mem::take(&mut kept[1]);
    Ok(Output { status, stdout, stderr })
}
