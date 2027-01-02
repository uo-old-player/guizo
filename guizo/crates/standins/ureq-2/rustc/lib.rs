// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `ureq` 2 calls.

use std::collections::HashMap;
use std::error::Error as _;
use std::io::{self, Read};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The kinds of `io::Error` that keep their name on the way over. The front has the same list.
const IO: [io::ErrorKind; 18] = [
    io::ErrorKind::Other,
    io::ErrorKind::NotFound,
    io::ErrorKind::PermissionDenied,
    io::ErrorKind::ConnectionRefused,
    io::ErrorKind::ConnectionReset,
    io::ErrorKind::ConnectionAborted,
    io::ErrorKind::NotConnected,
    io::ErrorKind::AddrInUse,
    io::ErrorKind::AddrNotAvailable,
    io::ErrorKind::BrokenPipe,
    io::ErrorKind::WouldBlock,
    io::ErrorKind::InvalidInput,
    io::ErrorKind::InvalidData,
    io::ErrorKind::TimedOut,
    io::ErrorKind::WriteZero,
    io::ErrorKind::Interrupted,
    io::ErrorKind::Unsupported,
    io::ErrorKind::UnexpectedEof,
];

pub struct IoFailure {
    pub kind: u8,
    pub message: String,
}

fn failure(why: &io::Error) -> IoFailure {
    let kind = IO.iter().position(|kind| *kind == why.kind()).unwrap_or(0) as u8;
    IoFailure { kind, message: why.to_string() }
}

/// A `ureq::Transport` as plain data.
pub struct Transport {
    pub kind: u8,
    pub message: Option<String>,
    pub url: Option<String>,
    pub source: Option<IoFailure>,
}

fn said(why: ureq::Error) -> Transport {
    let kind = why.kind() as u8;
    let Some(why) = why.into_transport() else {
        return Transport { kind, message: None, url: None, source: None };
    };
    let source = why.source().map(|source| match source.downcast_ref::<io::Error>() {
        Some(source) => failure(source),
        None => IoFailure { kind: 0, message: source.to_string() },
    });
    let (message, url) = (why.message().map(String::from), why.url().map(|url| url.to_string()));
    Transport { kind, message, url, source }
}

pub struct Config {
    pub timeout: Option<Duration>,
    pub timeout_connect: Option<Duration>,
    pub timeout_read: Option<Duration>,
    pub timeout_write: Option<Duration>,
    pub redirects: Option<u32>,
    pub user_agent: Option<String>,
    /// The front resolves the names and tells the addresses with `learn`.
    pub resolves: bool,
}

pub struct Call {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub timeout: Option<Duration>,
}

pub enum Payload {
    Nothing,
    Bytes(Vec<u8>),
    Text(String),
    Form(Vec<(String, String)>),
    Json(Vec<u8>),
    Stream(Vec<u8>),
}

type Known = Arc<Mutex<HashMap<String, Vec<SocketAddr>>>>;

#[derive(Clone)]
pub struct Agent {
    agent: ureq::Agent,
    known: Known,
}

impl Agent {
    pub fn new(config: &Config) -> Agent {
        let mut builder = ureq::AgentBuilder::new();
        if let Some(limit) = config.timeout {
            builder = builder.timeout(limit);
        }
        if let Some(limit) = config.timeout_connect {
            builder = builder.timeout_connect(limit);
        }
        if let Some(limit) = config.timeout_read {
            builder = builder.timeout_read(limit);
        }
        if let Some(limit) = config.timeout_write {
            builder = builder.timeout_write(limit);
        }
        if let Some(count) = config.redirects {
            builder = builder.redirects(count);
        }
        if let Some(name) = &config.user_agent {
            builder = builder.user_agent(name);
        }
        let known = Known::default();
        if config.resolves {
            let known = known.clone();
            // The front follows the redirects, so that it can resolve each new name.
            builder = builder.redirects(0).resolver(move |netloc: &str| {
                let found = known.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(netloc).cloned();
                found.ok_or_else(|| io::Error::other("no address was resolved for this name"))
            });
        }
        Agent { agent: builder.build(), known }
    }

    pub fn learn(&self, netloc: &str, addresses: Vec<String>) {
        let addresses = addresses.iter().filter_map(|address| address.parse().ok()).collect();
        self.known.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(netloc.to_string(), addresses);
    }

    pub fn run(&self, call: &Call, payload: &Payload) -> Result<Response, Transport> {
        let mut request = self.agent.request(&call.method, &call.url);
        for (name, value) in &call.headers {
            request = request.set(name, value);
        }
        if let Some(limit) = call.timeout {
            request = request.timeout(limit);
        }
        let done = match payload {
            Payload::Nothing => request.call(),
            Payload::Bytes(data) => request.send_bytes(data),
            Payload::Text(data) => request.send_string(data),
            Payload::Form(pairs) => {
                let pairs: Vec<(&str, &str)> = pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                request.send_form(&pairs)
            }
            Payload::Json(data) => {
                if request.header("Content-Type").is_none() {
                    request = request.set("Content-Type", "application/json");
                }
                request.send_bytes(data)
            }
            Payload::Stream(data) => request.send(&data[..]),
        };
        match done {
            Ok(inner) => Ok(Response { inner, from: None }),
            Err(ureq::Error::Status(status, inner)) => {
                // Only `Display` tells where a redirected request began.
                let whole = ureq::Error::Status(status, inner);
                let text = whole.to_string();
                let from = text.split_once(" (redirected from ").map(|(_, rest)| rest.trim_end_matches(')').to_string());
                match whole.into_response() {
                    Some(inner) => Ok(Response { inner, from }),
                    None => unreachable!(),
                }
            }
            Err(why) => Err(said(why)),
        }
    }
}

/// What a response says before its body.
pub struct Head {
    pub status: u16,
    pub status_text: String,
    pub http_version: String,
    pub url: String,
    pub from: Option<String>,
    pub headers: Vec<(String, Option<String>)>,
}

pub struct Response {
    inner: ureq::Response,
    from: Option<String>,
}

impl Response {
    pub fn head(&self) -> Head {
        let r = &self.inner;
        let headers = r.headers_names().into_iter().map(|name| {
            let value = r.header(&name).map(String::from);
            (name, value)
        });
        Head {
            status: r.status(),
            status_text: r.status_text().to_string(),
            http_version: r.http_version().to_string(),
            url: r.get_url().to_string(),
            from: self.from.clone(),
            headers: headers.collect(),
        }
    }

    pub fn into_string(self) -> Result<String, IoFailure> {
        self.inner.into_string().map_err(|why| failure(&why))
    }

    pub fn into_reader(self) -> Reader {
        Reader(self.inner.into_reader())
    }
}

pub struct Reader(Box<dyn Read + Send + Sync>);

impl Reader {
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, IoFailure> {
        self.0.read(buffer).map_err(|why| failure(&why))
    }
}

pub fn parse(text: &str) -> Result<Response, Transport> {
    match text.parse::<ureq::Response>() {
        Ok(inner) => Ok(Response { inner, from: None }),
        Err(why) => Err(said(why)),
    }
}

/// The URL with more pairs in its query, or as it was if it can't be read.
pub fn with_query(url: &str, pairs: Vec<(String, String)>) -> String {
    match url::Url::parse(url) {
        Ok(mut read) if read.host_str().is_some() => {
            read.query_pairs_mut().extend_pairs(pairs);
            read.to_string()
        }
        _ => url.to_string(),
    }
}

/// (host, `host:port`, the URL as `ureq` writes it) of what `ureq` will have to resolve.
pub fn netloc(url: &str) -> Option<(String, String, String)> {
    let read = url::Url::parse(url).ok()?;
    if !matches!(read.scheme(), "http" | "https") {
        return None;
    }
    let host = read.host_str()?.to_string();
    let netloc = format!("{}:{}", host, read.port_or_known_default()?);
    Some((host, netloc, read.to_string()))
}

pub fn join(base: &str, location: &str) -> Option<String> {
    url::Url::parse(base).ok()?.join(location).ok().map(|url| url.to_string())
}
