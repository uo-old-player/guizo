// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `ctrlc` calls. The handler of the program can't come over here, so the one that the real crate
//! gets only says that a signal came, and `wait` returns.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, channel};

use ctrlc::Error;

static CAME: Mutex<Option<Receiver<()>>> = Mutex::new(None);

/// Takes the signals. An error is whether a handler was there, and its text.
pub fn install(overwrite: bool) -> Result<(), (bool, String)> {
    let (send, receive) = channel();
    let handler = move || drop(send.send(()));
    let done = if overwrite { ctrlc::set_handler(handler) } else { ctrlc::try_set_handler(handler) };
    match done {
        Ok(()) => {
            *CAME.lock().unwrap() = Some(receive);
            Ok(())
        }
        Err(Error::System(why)) => Err((false, why.to_string())),
        Err(why) => Err((matches!(why, Error::MultipleHandlers), why.to_string())),
    }
}

/// Returns when a signal came, once for each.
pub fn wait() {
    if let Some(came) = &*CAME.lock().unwrap() {
        came.recv().expect("the handler of the real crate is never dropped");
    }
}
