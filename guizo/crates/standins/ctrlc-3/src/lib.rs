// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `ctrlc` 3. The real crate, which `rustc` builds, takes the signals, and a thread of this program calls
//! the handler, as a thread of the real crate does. Not here: `Signal`, and `SignalType` with it.

use std::fmt;
use std::io;
use std::thread;

#[derive(Debug)]
pub enum Error {
    MultipleHandlers,
    System(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Error::MultipleHandlers => "Ctrl-C error: Ctrl-C signal handler already registered",
            Error::System(_) => "Ctrl-C error: Unexpected system error",
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

/// Calls `user_handler` for each signal, on a thread of its own. It takes the place of a handler that is not of `ctrlc`.
pub fn set_handler<F>(user_handler: F) -> Result<(), Error>
where
    F: FnMut() + 'static + Send,
{
    install(user_handler, true)
}

/// The same, but it gives an error if the signal has a handler of any kind.
pub fn try_set_handler<F>(user_handler: F) -> Result<(), Error>
where
    F: FnMut() + 'static + Send,
{
    install(user_handler, false)
}

fn install<F>(mut user_handler: F, overwrite: bool) -> Result<(), Error>
where
    F: FnMut() + 'static + Send,
{
    match ctrlc_rustc::install(overwrite) {
        Ok(()) => {}
        Err((true, _)) => return Err(Error::MultipleHandlers),
        Err((false, text)) => return Err(Error::System(io::Error::other(text))),
    }
    let made = thread::Builder::new().name("ctrl-c".into()).spawn(move || {
        loop {
            ctrlc_rustc::wait();
            user_handler();
        }
    });
    made.map(|_| ()).map_err(Error::System)
}
