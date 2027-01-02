// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Two ideas are after Blood, https://github.com/anomalyco/blood, commit 63a0c19c18d48c8789183b847d10446208451af2, MIT:
// a core that answers lines and opens nothing, and a version of its own for each client. No code was taken.

//! `mcp`: a server of tools for agents, over the Model Context Protocol, versions 2025-06-18 and 2025-11-25.
//!
//! An agent starts the program, and the two speak JSON-RPC 2.0 over standard input and output, one message on each
//! line. `Server::tool` adds a tool with the schema of what it takes, and a function. The server answers what the
//! protocol asks for, and calls the function only with arguments that fit the schema.
//!
//! - `rpc` has the messages of JSON-RPC and the lines, for another protocol over them.
//! - `Server::answer` takes one line and gives one, so a test needs no program.
//!
//! What the agent sends comes from a model, and a model reads what strangers write. A line has a limit, a broken one is
//! answered with an error, and no input ends the program. What a tool may do is for you to bound.
//!
//! Not here: resources, prompts, the transport over HTTP, tasks, and requests from the server to the client. A call runs
//! to its end before the next line is read, so there is nothing to cancel.

pub mod rpc;
mod server;

pub use server::{Answer, Server, Tool, ToolError, VERSIONS};

#[cfg(test)]
mod tests;
