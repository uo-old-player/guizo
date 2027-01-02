// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `client` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! Requests over HTTP/2 (RFC 9113). `http2::client` has the frames, the streams and the windows. This has the socket,
//! and says what a request and an answer are in fields.
//!
//! `Session` keeps one connection and sends one request after the other on it. `crate::send` makes one for a single
//! request when `Options.http` lets it.
//!
//! What it keeps, tested in `tests/h2.rs` and, against the server of Node, in `tests/node.rs`:
//! - an answer that breaks section 8 is `Malformed`: a status that is missing, twice there or no number, a name with a
//!   capital letter, a field that belongs to a connection, a byte that would end a field in HTTP/1.1, and a body of
//!   another length than `content-length` says;
//! - the limits and the deadline of `Options` hold as they do in HTTP/1.1;
//! - `authorization` and `cookie` never enter a table of HPACK (RFC 7541 section 7.1.3);
//! - after an error the session sends nothing more.
//!
//! `Request::expect_continue` waits for nothing here: the server stops a body that it does not want.

use crate::request::Request;
use crate::url::Url;
use crate::{dial, Conn, Error, Explain, Http, Options, Response, BODY_ENDED, MAX_INTERIM};
use http2::client::{Config, Connection, Event};
use http2::frame::ErrorCode;
use http2::hpack::Header;
use std::io::{self, Read, Write};
use std::time::Instant;

/// One HTTP/2 connection to one server.
pub struct Session {
    conn: Conn,
    wire: Connection,
    /// The server that it was made to: `https`, the host in small letters, and the port.
    place: (bool, String, u16),
    broken: bool,
}

pub(crate) fn place(url: &Url) -> (bool, String, u16) {
    (url.secure, crate::pool::normalize_host(&url.host), url.port)
}

impl Session {
    /// Connects to the server of `url`, which has to speak HTTP/2. For `http://` the client starts with HTTP/2 at once,
    /// so the server has to expect it (section 3.3).
    pub fn connect(url: &str, options: &Options) -> Result<Session, Error> {
        let url = Url::parse(url)?;
        let deadline = Instant::now().checked_add(options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
        let conn = dial(&url, options, deadline, Http::Two)?;
        if url.secure && !conn.is_h2() {
            return Err(Error::Malformed("the server does not speak HTTP/2"));
        }
        Session::over(conn, &url, options)
    }

    pub(crate) fn over(conn: Conn, url: &Url, options: &Options) -> Result<Session, Error> {
        // No more than twice what may be kept of a head, since a block of fields can take more room than their text.
        let most = options.max_head.saturating_mul(2).clamp(16 << 10, 1 << 20) as u32;
        let wire = Connection::new(Config { max_header_list_size: most, ..Config::default() }).ok_or(Error::BadRequest("the window"))?;
        Ok(Session { conn, wire, place: place(url), broken: false })
    }

    /// Whether another request can go on this connection: nothing went wrong on it, and the server did not end it.
    pub fn is_open(&self) -> bool {
        !self.broken && self.wire.has_room()
    }

    /// Sends `request`, which has to be for the server of this session, and reads the whole answer.
    pub fn send(&mut self, request: &Request, options: &Options) -> Result<Response, Error> {
        let deadline = Instant::now().checked_add(options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
        self.exchange(request, options, deadline)
    }

    pub(crate) fn exchange(&mut self, request: &Request, options: &Options, deadline: Instant) -> Result<Response, Error> {
        if place(request.url()) != self.place {
            return Err(Error::BadRequest("the session is with another server"));
        }
        if !self.is_open() {
            return Err(Error::Malformed("the server takes no more requests on this connection"));
        }
        self.conn.set_deadline(deadline);
        let done = self.talk(request, options);
        if done.is_err() {
            self.broken = true;
            let _ = self.flush();
        }
        done
    }

    /// Says goodbye. An error changes nothing any more.
    pub fn close(mut self) {
        self.wire.go_away();
        let _ = self.flush();
    }

    fn flush(&mut self) -> Result<(), Error> {
        let bytes = self.wire.take_output();
        self.conn.write_all(&bytes).map_err(|e| self.conn.explain(e))
    }

    fn talk(&mut self, request: &Request, options: &Options) -> Result<Response, Error> {
        let body = request.body_bytes();
        let stream = self.wire.open(&fields_of(request), body.is_empty()).ok_or(Error::Malformed("the server takes no more requests on this connection"))?;
        let mut answer = Answer { bodiless: request.method() == "HEAD", ..Answer::default() };
        let (mut sent, mut interim) = (0, 0);
        let mut buf = vec![0u8; 32 * 1024];
        loop {
            if sent < body.len() {
                sent += self.wire.send_data(stream, &body[sent..]);
            }
            // A server may answer and close before it has read the whole body. Its answer is there to read then.
            let written = self.flush();
            let n = match self.conn.read(&mut buf) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => return written.and(Err(self.conn.explain(e))),
                Ok(n) => n,
            };
            if n == 0 {
                let early = if answer.head.is_some() { BODY_ENDED } else { "the answer ended inside its head" };
                return written.and(Err(Error::Malformed(early)));
            }
            for event in self.wire.recv(&buf[..n]) {
                match event {
                    Event::Interim { stream: on, .. } if on == stream => {
                        interim += 1;
                        if interim > MAX_INTERIM {
                            return Err(Error::TooLarge("interim answers"));
                        }
                    }
                    Event::Response { stream: on, headers, end_stream } if on == stream => {
                        answer.start(headers, options)?;
                        if end_stream {
                            return answer.whole();
                        }
                    }
                    Event::Data { stream: on, data, end_stream } => {
                        self.wire.release(on, data.len() as u32);
                        if on == stream {
                            answer.more(&data, options)?;
                            if end_stream {
                                return answer.whole();
                            }
                        }
                    }
                    // What they say is left out, as in HTTP/1.1. They still have to be fields.
                    Event::Trailers { stream: on, headers } if on == stream => {
                        if headers.len() > options.max_headers {
                            return Err(Error::TooLarge("the fields"));
                        }
                        for one in &headers {
                            field_of(one)?;
                        }
                        return answer.whole();
                    }
                    Event::Reset { stream: on, code, processed } if on == stream => {
                        return Err(Error::Malformed(match (processed, code) {
                            (false, _) => "the server did not look at the request",
                            (true, ErrorCode::HTTP_1_1_REQUIRED) => "the server wants HTTP/1.1 for this",
                            (true, _) if answer.head.is_some() => BODY_ENDED,
                            (true, _) => "the server ended the stream without an answer",
                        }));
                    }
                    _ => {}
                }
            }
            if self.wire.failed().is_some() {
                return Err(Error::Malformed("the server broke a rule of HTTP/2"));
            }
        }
    }
}

/// The fields of a connection, which HTTP/2 has no place for (section 8.2.2).
fn is_of_a_connection(name: &str) -> bool {
    ["connection", "keep-alive", "proxy-connection", "transfer-encoding", "upgrade"].contains(&name)
}

/// The head of a request, with its names in small letters. A field that only a connection of HTTP/1.1 has is left out.
pub(crate) fn fields_of(request: &Request) -> Vec<Header> {
    let url = request.url();
    let scheme: &[u8] = if url.secure { b"https" } else { b"http" };
    let mut out = vec![
        Header::new(b":method", request.method().as_bytes()),
        Header::new(b":scheme", scheme),
        Header::new(b":authority", url.authority().as_bytes()),
        Header::new(b":path", url.target.as_bytes()),
    ];
    for (name, value) in request.fields() {
        let name = name.to_ascii_lowercase();
        // A value has no space at its ends (section 8.2.1). In HTTP/1.1 a server takes it away.
        let value = value.trim_matches([' ', '\t']);
        if is_of_a_connection(&name) || (name == "te" && !value.eq_ignore_ascii_case("trailers")) {
            continue;
        }
        let secret = name == "authorization" || name == "cookie" || name == "proxy-authorization";
        out.push(if secret { Header::sensitive(name.as_bytes(), value.as_bytes()) } else { Header::new(name.as_bytes(), value.as_bytes()) });
    }
    if request.has_body() || request.method() == "POST" || request.method() == "PUT" {
        out.push(Header::new(b"content-length", request.body_bytes().len().to_string().as_bytes()));
    }
    out
}

/// A field of an answer as text, if it is one.
fn field_of(field: &Header) -> Result<(String, String), Error> {
    let name = std::str::from_utf8(&field.name).map_err(|_| Error::Malformed("a field name"))?;
    let token = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"!#$%&'*+-.^_`|~".contains(&b);
    if name.is_empty() || !name.bytes().all(token) {
        return Err(Error::Malformed("a field name"));
    }
    if is_of_a_connection(name) {
        return Err(Error::Malformed("a field that HTTP/2 has no place for"));
    }
    let value = std::str::from_utf8(&field.value).map_err(|_| Error::Malformed("a field value"))?;
    let space = |b: Option<u8>| matches!(b, Some(b' ' | b'\t'));
    if value.bytes().any(|b| (b < b' ' && b != b'\t') || b == 0x7f) || space(value.bytes().next()) || space(value.bytes().next_back()) {
        return Err(Error::Malformed("a field value"));
    }
    Ok((name.to_string(), value.to_string()))
}

/// What has come of an answer.
#[derive(Default)]
pub(crate) struct Answer {
    pub(crate) head: Option<Response>,
    /// Whether it has no body, whatever its fields say.
    pub(crate) bodiless: bool,
    pub(crate) length: Option<usize>,
}

impl Answer {
    pub(crate) fn start(&mut self, fields: Vec<Header>, options: &Options) -> Result<(), Error> {
        if fields.len() > options.max_headers.saturating_add(1) {
            return Err(Error::TooLarge("the fields"));
        }
        if fields.iter().map(|f| f.name.len() + f.value.len() + 4).sum::<usize>() > options.max_head {
            return Err(Error::TooLarge("the head"));
        }
        let mut fields = fields.into_iter();
        // The status comes first, and a second one is no name of a field.
        let status = match fields.next() {
            Some(first) if first.name == b":status" => first.value,
            _ => return Err(Error::Malformed("the answer has no status")),
        };
        if status.len() != 3 || !status.iter().all(u8::is_ascii_digit) || status[0] == b'0' {
            return Err(Error::Malformed("the status is not a number"));
        }
        let status = status.iter().fold(0u16, |sum, b| sum * 10 + u16::from(b - b'0'));
        let mut headers = Vec::new();
        for field in fields {
            let (name, value) = field_of(&field)?;
            if name == "content-length" {
                let digits = !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit());
                let length = if digits { value.parse::<usize>().ok() } else { None };
                if length.is_none() || (self.length.is_some() && self.length != length) {
                    return Err(Error::Malformed("the content length"));
                }
                self.length = length;
            }
            headers.push((name, value));
        }
        self.bodiless = self.bodiless || status == 204 || status == 304;
        if !self.bodiless && self.length.is_some_and(|n| n > options.max_body) {
            return Err(Error::TooLarge("the body"));
        }
        self.head = Some(Response { status, headers, body: Vec::new() });
        Ok(())
    }

    pub(crate) fn more(&mut self, data: &[u8], options: &Options) -> Result<(), Error> {
        let Some(head) = self.head.as_mut() else { return Err(Error::Malformed("the answer has no status")) };
        if self.bodiless && !data.is_empty() {
            return Err(Error::Malformed("a body where none can be"));
        }
        if data.len() > options.max_body - head.body.len() {
            return Err(Error::TooLarge("the body"));
        }
        head.body.extend_from_slice(data);
        Ok(())
    }

    pub(crate) fn whole(self) -> Result<Response, Error> {
        let head = self.head.ok_or(Error::Malformed("the answer has no status"))?;
        match self.length {
            Some(length) if !self.bodiless && length > head.body.len() => Err(Error::Malformed(BODY_ENDED)),
            Some(length) if !self.bodiless && length != head.body.len() => Err(Error::Malformed("the content length")),
            _ => Ok(head),
        }
    }
}
