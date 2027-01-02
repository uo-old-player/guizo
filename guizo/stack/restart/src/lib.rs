// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Keeps a server running when one of its functions panics.
//!
//! In Rattle a panic ends its process. [`supervise`] runs the server in a worker process and starts a new
//! one in place of each that ends. A program asks [`worker`] first:
//!
//! ```ignore
//! if restart::worker() {
//!     return server::serve(TcpListener::bind("127.0.0.1:8080")?, router());
//! }
//! let mut command = Command::new(std::env::current_exe()?);
//! restart::supervise(&mut command, &AtomicBool::new(false))?;
//! ```
//!
//! A program with `Command` is built with `--unproved`. Where it stops: Linux only. The connections of the
//! worker that ended are lost, and nothing listens until the new one has bound the port. What the functions
//! keep in memory is lost with it. Tested, not proved.

#![cfg(target_os = "linux")]

use std::fs;
use std::io;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

/// The variable that a worker finds: the process number of its supervisor.
const SUPERVISOR: &str = "RESTART_SUPERVISOR";
/// How often the supervisor looks at its worker, and a worker at its supervisor.
const LOOK: Duration = Duration::from_millis(20);
const ORPHAN_LOOK: Duration = Duration::from_millis(200);
/// A worker that ends sooner than this never served. After `EARLY_ENDS` of them in a row, the supervisor
/// gives up.
const EARLY: Duration = Duration::from_secs(1);
const EARLY_ENDS: u32 = 5;

/// Whether this process is a worker that [`supervise`] started. A worker ends when its supervisor is
/// gone. Call it once.
///
/// A program that a worker starts inherits the variable that says it is a worker, unless its `Command`
/// removes `RESTART_SUPERVISOR`.
pub fn worker() -> bool {
    let supervisor = match std::env::var(SUPERVISOR) {
        Ok(number) => number,
        Err(_) => return false,
    };
    thread::spawn(move || {
        while parent().is_none_or(|number| number == supervisor) {
            thread::sleep(ORPHAN_LOOK);
        }
        std::process::exit(0);
    });
    true
}

// The process number of the parent, or `None` when it cannot be read.
fn parent() -> Option<String> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let after = status.split_once("\nPPid:")?.1;
    Some(after.lines().next()?.trim().to_string())
}

/// Keeps one process of `command` running, until `stop` is true. Then it kills it, and says how many
/// processes it started in place of one that ended.
///
/// It is an error when a process cannot be started, and when processes end as soon as they start, five
/// times in a row.
pub fn supervise(command: &mut Command, stop: &AtomicBool) -> io::Result<u64> {
    command.env(SUPERVISOR, std::process::id().to_string());
    let mut child = command.spawn()?;
    let result = watch(command, stop, &mut child);
    // One that ended already is as good.
    let _ = child.kill();
    let _ = child.wait();
    result
}

fn watch(command: &mut Command, stop: &AtomicBool, child: &mut Child) -> io::Result<u64> {
    let mut since = Instant::now();
    let mut replaced = 0;
    let mut early = 0;
    while !stop.load(Ordering::SeqCst) {
        if child.try_wait()?.is_some() {
            if since.elapsed() < EARLY {
                early += 1;
                if early >= EARLY_ENDS {
                    return Err(io::Error::other("the worker ends as soon as it starts"));
                }
            } else {
                early = 0;
            }
            *child = command.spawn()?;
            since = Instant::now();
            replaced += 1;
        }
        thread::sleep(LOOK);
    }
    Ok(replaced)
}
