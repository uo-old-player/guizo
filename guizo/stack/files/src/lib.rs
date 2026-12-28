// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/files/src/lib.rs, commit
// a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

//! `files`: serve a folder of static files, with `ETag`, conditional
//! requests and `Range`. See issue #275 (part of #69).
//!
//! Owns: the decisions (which file a path means, whether a condition holds,
//! which bytes are sent, where the redirect from `/folder` to `/folder/`
//! points) in the pure modules `path`, `date`, `condition`, `range`, `mime`,
//! `plan` and `location`, and the small part that touches the disk, `Files`
//! in `serve`. The pure modules never see the file system or the clock, so
//! each rule can be tested, and later proved, on its own.
//! Never absorbs: the socket, which is `server`; routing beyond one folder
//! under one prefix, which is `http::router`.

pub mod condition;
pub mod date;
pub mod location;
pub mod mime;
pub mod path;
pub mod plan;
pub mod range;
pub mod serve;

pub use serve::Files;

#[cfg(test)]
mod tests;
