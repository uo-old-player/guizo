// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/ui-terminal/src/lib.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

//! `ui_terminal`: shows a `ui_state` app in a terminal and lets a person use it.
//! See issue #885.
//!
//! Owns: turning an element tree into cells, terminal input into the app's
//! events, and frames into bytes. Never absorbs: the app's logic, which is the
//! same as in a browser.
//!
//! All but `screen` is plain data in, data out: `Session` takes inputs and
//! gives frames, so an app can be tested with no terminal.

pub mod fields;
pub mod follow;
pub mod keys;
pub mod layout;
pub mod paint;
pub mod screen;
pub mod session;
pub mod style;
pub mod width;

pub use keys::Input;
pub use screen::run;
pub use session::Session;

#[cfg(test)]
mod tests;
