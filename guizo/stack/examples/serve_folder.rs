// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Serves the files of a folder over HTTP or HTTPS, and sends back each message of a WebSocket that opens `/echo`.
//!
//! Usage: serve_folder FOLDER [ADDRESS [CHAIN.pem KEY.pem]]
//! The address is 127.0.0.1:8080 if none is given. With port 0 the system chooses one, and the first line that
//! this prints says which.
//!
//! With a chain of certificates and the key of the first, a P-256 one, it speaks TLS 1.3. There is no login here: whoever
//! reaches the address reads the folder.

use files::serve::Files;
use http::response::Response;
use http::router::Router;
use https::Tls;
use server::{Call, Handler};
use std::env;
use std::net::TcpListener;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;
use ws::blocking::Socket;
use ws::connection::Connection;
use ws::decode::{Limits, Message};
use ws::handshake;

/// The most bytes that one message of a WebSocket may have.
const MAX_MESSAGE: usize = 1 << 20;
/// How long a WebSocket may say nothing before it is closed.
const SILENCE: Duration = Duration::from_secs(60);

/// The other end hears only what it said itself, so the page that opened it, its `Origin`, is not asked for.
fn echo(call: &Call) -> Response {
    let handshake = match handshake::accept(call.request, &[]) {
        Ok(handshake) => handshake,
        Err(refusal) => return refusal.response(),
    };
    handshake.response().switching(|stream, early| {
        if stream.set_read_timeout(Some(SILENCE)).is_err() {
            return;
        }
        let mut socket = Socket::new(stream, Connection::server(Limits::new(MAX_MESSAGE)), early);
        // An error here is a client that went away or broke the protocol. The connection ends in both cases.
        while let Ok(Some(message)) = socket.recv() {
            let sent = match message {
                Message::Text(text) => socket.send_text(&text),
                Message::Binary(data) => socket.send_binary(&data),
            };
            if sent.is_err() {
                return;
            }
        }
    })
}

fn run(folder: &str, address: &str, tls: Option<Tls>) -> std::io::Result<()> {
    let files = Files::new(folder, "")?.redirect(true);
    let router = files.mount(Router::new().route("GET", "/echo", Box::new(echo) as Handler));
    let listener = TcpListener::bind(address)?;
    println!("{}://{}/", if tls.is_some() { "https" } else { "http" }, listener.local_addr()?);
    // A thread for each connection. `server::serve_async` keeps to a few threads, and speaks only HTTP/1.1.
    match tls {
        Some(tls) => https::serve(listener, router, tls),
        None => server::serve(listener, router),
    }
}

fn main() -> ExitCode {
    let words: Vec<String> = env::args().skip(1).collect();
    let (folder, address, files) = match words.as_slice() {
        [folder] => (folder.as_str(), "127.0.0.1:8080", None),
        [folder, address] => (folder.as_str(), address.as_str(), None),
        [folder, address, chain, key] => (folder.as_str(), address.as_str(), Some((chain.as_str(), key.as_str()))),
        _ => {
            eprintln!("usage: serve_folder FOLDER [ADDRESS [CHAIN.pem KEY.pem]]");
            return ExitCode::from(2);
        }
    };
    let tls = match files.map(|(chain, key)| Tls::from_pem_files(Path::new(chain), Path::new(key))) {
        None => None,
        Some(Ok(tls)) => Some(tls),
        Some(Err(error)) => {
            eprintln!("serve_folder: {error}");
            return ExitCode::FAILURE;
        }
    };
    match run(folder, address, tls) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("serve_folder: {error}");
            ExitCode::FAILURE
        }
    }
}
