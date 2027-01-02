// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/http2/src/lib.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and the client's side of a connection.

//! `http2`: HTTP/2 for the Rattle back end. See issue #272.
//!
//! Owns (currently): pure RFC 7541 HPACK header compression (`hpack`): the
//! primitives and whole header blocks, encoded and decoded, with no I/O and no
//! `unsafe`; and frames (RFC 9113): reading and writing each of the ten
//! types with section 6's rules checked (`frame`); and the server's stream
//! states and flow-control windows (`stream`); and one server connection
//! driven from bytes to events and back (`conn`). The `server` crate runs
//! it on its sockets. For a WebSocket over HTTP/2 (RFC 8441) it has the
//! transport's half and nothing of WebSockets: the setting, and a stream
//! that is a tunnel (`conn::Connection::tunnel`). `client` is the other side of a
//! connection, for the `client` crate, and was written for Guizo.
//!
//! Like the rest of `stack/`, these files use Rattle's Rust dialect (`.rs`),
//! so Rattle builds them; contracts come when moved to `.rt`.

pub mod client;
pub mod conn;
pub mod frame;
pub mod hpack;
pub mod stream;

#[cfg(test)]
mod client_tests;
#[cfg(test)]
mod tests;
