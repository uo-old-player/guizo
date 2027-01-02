// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `ureq` 2 for a client of HTTP. `rustc` builds the real crate, and this calls it.
//!
//! Not here: proxies, cookies, middleware, a TLS setup of your own, `https_only`, `no_delay`, the limits of the pool,
//! `redirect_auth_headers`, `RequestUrl` and the other getters of a request, `Transport::url`, and `all`, `charset`
//! and the addresses of a response. What `send` reads goes to memory before it goes out. With a `resolver` of yours,
//! each name is resolved before the request, also when a connection is kept.

use std::io::{self, Read};
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{error, fmt};

#[cfg(feature = "json")]
pub use {serde, serde_json};
#[cfg(feature = "json")]
pub use serde_json::json;

/// The list of the other side, in the same order.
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

fn io_error(why: ureq_rustc::IoFailure) -> io::Error {
    io::Error::new(IO[usize::from(why.kind)], why.message)
}

pub trait Resolver: Send + Sync {
    fn resolve(&self, netloc: &str) -> io::Result<Vec<SocketAddr>>;
}

impl<F> Resolver for F
where
    F: Fn(&str) -> io::Result<Vec<SocketAddr>> + Send + Sync,
{
    fn resolve(&self, netloc: &str) -> io::Result<Vec<SocketAddr>> {
        self(netloc)
    }
}

pub struct AgentBuilder {
    config: ureq_rustc::Config,
    resolver: Option<Arc<Box<dyn Resolver>>>,
}

impl AgentBuilder {
    pub fn new() -> Self {
        let config = ureq_rustc::Config {
            timeout: None,
            timeout_connect: None,
            timeout_read: None,
            timeout_write: None,
            redirects: None,
            user_agent: None,
            resolves: false,
        };
        AgentBuilder { config, resolver: None }
    }

    pub fn timeout(mut self, limit: Duration) -> Self {
        self.config.timeout = Some(limit);
        self
    }

    pub fn timeout_connect(mut self, limit: Duration) -> Self {
        self.config.timeout_connect = Some(limit);
        self
    }

    pub fn timeout_read(mut self, limit: Duration) -> Self {
        self.config.timeout_read = Some(limit);
        self
    }

    pub fn timeout_write(mut self, limit: Duration) -> Self {
        self.config.timeout_write = Some(limit);
        self
    }

    pub fn redirects(mut self, count: u32) -> Self {
        self.config.redirects = Some(count);
        self
    }

    pub fn user_agent(mut self, name: &str) -> Self {
        self.config.user_agent = Some(name.to_string());
        self
    }

    pub fn resolver(mut self, resolver: impl Resolver + 'static) -> Self {
        self.resolver = Some(Arc::new(Box::new(resolver)));
        self.config.resolves = true;
        self
    }

    pub fn build(self) -> Agent {
        Agent {
            raw: ureq_rustc::Agent::new(&self.config),
            redirects: self.config.redirects.unwrap_or(5),
            timeout: self.config.timeout,
            resolver: self.resolver,
        }
    }
}

#[derive(Clone)]
pub struct Agent {
    raw: ureq_rustc::Agent,
    redirects: u32,
    timeout: Option<Duration>,
    resolver: Option<Arc<Box<dyn Resolver>>>,
}

impl fmt::Debug for Agent {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Agent(..)")
    }
}

impl Agent {
    pub fn new() -> Self {
        AgentBuilder::new().build()
    }

    pub fn request(&self, method: &str, path: &str) -> Request {
        let call = ureq_rustc::Call {
            method: method.to_string(),
            url: path.to_string(),
            headers: Vec::new(),
            timeout: None,
        };
        Request { agent: self.clone(), call }
    }

    pub fn get(&self, path: &str) -> Request {
        self.request("GET", path)
    }

    pub fn head(&self, path: &str) -> Request {
        self.request("HEAD", path)
    }

    pub fn patch(&self, path: &str) -> Request {
        self.request("PATCH", path)
    }

    pub fn post(&self, path: &str) -> Request {
        self.request("POST", path)
    }

    pub fn put(&self, path: &str) -> Request {
        self.request("PUT", path)
    }

    pub fn delete(&self, path: &str) -> Request {
        self.request("DELETE", path)
    }
}

pub fn agent() -> Agent {
    Agent::new()
}

pub fn builder() -> AgentBuilder {
    AgentBuilder::new()
}

pub fn request(method: &str, path: &str) -> Request {
    agent().request(method, path)
}

pub fn get(path: &str) -> Request {
    request("GET", path)
}

pub fn head(path: &str) -> Request {
    request("HEAD", path)
}

pub fn patch(path: &str) -> Request {
    request("PATCH", path)
}

pub fn post(path: &str) -> Request {
    request("POST", path)
}

pub fn put(path: &str) -> Request {
    request("PUT", path)
}

pub fn delete(path: &str) -> Request {
    request("DELETE", path)
}

#[must_use = "Requests do nothing until consumed by `call()`"]
pub struct Request {
    agent: Agent,
    call: ureq_rustc::Call,
}

impl Clone for Request {
    fn clone(&self) -> Self {
        let call = ureq_rustc::Call {
            method: self.call.method.clone(),
            url: self.call.url.clone(),
            headers: self.call.headers.clone(),
            timeout: self.call.timeout,
        };
        Request { agent: self.agent.clone(), call }
    }
}

impl fmt::Debug for Request {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(to, "Request({} {})", self.call.method, self.call.url)
    }
}

impl Request {
    pub fn set(mut self, header: &str, value: &str) -> Self {
        self.call.headers.push((header.to_string(), value.to_string()));
        self
    }

    pub fn query(mut self, param: &str, value: &str) -> Self {
        let pairs = vec![(param.to_string(), value.to_string())];
        self.call.url = ureq_rustc::with_query(&self.call.url, pairs);
        self
    }

    pub fn query_pairs<'a, P>(mut self, pairs: P) -> Self
    where
        P: IntoIterator<Item = (&'a str, &'a str)>,
    {
        let pairs = pairs.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        self.call.url = ureq_rustc::with_query(&self.call.url, pairs);
        self
    }

    pub fn timeout(mut self, limit: Duration) -> Self {
        self.call.timeout = Some(limit);
        self
    }

    pub fn call(self) -> Result<Response, Error> {
        self.run(ureq_rustc::Payload::Nothing)
    }

    pub fn send_bytes(self, data: &[u8]) -> Result<Response, Error> {
        self.run(ureq_rustc::Payload::Bytes(data.to_vec()))
    }

    pub fn send_string(self, data: &str) -> Result<Response, Error> {
        self.run(ureq_rustc::Payload::Text(data.to_string()))
    }

    pub fn send_form(self, data: &[(&str, &str)]) -> Result<Response, Error> {
        let pairs = data.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        self.run(ureq_rustc::Payload::Form(pairs))
    }

    pub fn send(self, mut reader: impl Read) -> Result<Response, Error> {
        let mut data = Vec::new();
        reader.read_to_end(&mut data)?;
        self.run(ureq_rustc::Payload::Stream(data))
    }

    #[cfg(feature = "json")]
    pub fn send_json(self, data: impl serde::Serialize) -> Result<Response, Error> {
        let data = serde_json::to_vec(&data).expect("Failed to serialize data passed to send_json into JSON");
        self.run(ureq_rustc::Payload::Json(data))
    }

    fn run(self, payload: ureq_rustc::Payload) -> Result<Response, Error> {
        let Request { agent, call } = self;
        match &agent.resolver {
            None => {
                let raw = agent.raw.run(&call, &payload).map_err(transport)?;
                finish(Response::from_raw(raw))
            }
            Some(resolver) => follow(&agent, &***resolver, call, payload),
        }
    }
}

fn finish(response: Response) -> Result<Response, Error> {
    if response.status() >= 400 {
        Err(Error::Status(response.status(), response))
    } else {
        Ok(response)
    }
}

/// A request of an agent with a resolver of its own. It resolves each name, and follows the redirects as `ureq` does.
fn follow(
    agent: &Agent,
    resolver: &dyn Resolver,
    mut call: ureq_rustc::Call,
    mut payload: ureq_rustc::Payload,
) -> Result<Response, Error> {
    let deadline = call.timeout.or(agent.timeout).and_then(|limit| Instant::now().checked_add(limit));
    let mut first: Option<String> = None;
    let mut hops = 0;
    loop {
        if let Some((host, netloc, url)) = ureq_rustc::netloc(&call.url) {
            let url = first.get_or_insert(url).clone();
            let addresses = match resolver.resolve(&netloc) {
                Ok(addresses) => addresses,
                Err(why) => {
                    let message = format!("resolve dns name '{netloc}'");
                    return Err(Transport::error(ErrorKind::Dns, Some(message), Some(url), Some(why)));
                }
            };
            if addresses.is_empty() {
                let message = format!("No ip address for {host}");
                return Err(Transport::error(ErrorKind::Dns, Some(message), Some(url), None));
            }
            agent.raw.learn(&netloc, addresses.iter().map(|address| address.to_string()).collect());
        }
        if let Some(deadline) = deadline {
            call.timeout = Some(deadline.saturating_duration_since(Instant::now()));
        }
        let raw = match agent.raw.run(&call, &payload) {
            Ok(raw) => raw,
            Err(mut why) => {
                why.url = first.or(why.url);
                return Err(transport(why));
            }
        };
        let mut response = Response::from_raw(raw);
        let status = response.status();
        response.head.from = if hops > 0 { first.clone() } else { None };
        if !(300..399).contains(&status) || agent.redirects == 0 {
            return finish(response);
        }
        if hops + 1 >= agent.redirects {
            let message = format!("reached max redirects ({})", agent.redirects);
            return Err(Transport::error(ErrorKind::TooManyRedirects, Some(message), first, None));
        }
        let Some(location) = response.header("location") else {
            return finish(response);
        };
        let Some(next) = ureq_rustc::join(&call.url, location) else {
            let message = format!("Bad redirection: {location}");
            return Err(Transport::error(ErrorKind::InvalidUrl, Some(message), first, None));
        };
        let reads = call.method == "GET" || call.method == "HEAD";
        match status {
            301..=303 => {
                if !reads {
                    call.method = "GET".to_string();
                }
            }
            307 | 308 if reads || call.method == "OPTIONS" || call.method == "TRACE" => {}
            _ => return finish(response),
        }
        call.headers.retain(|(name, _)| {
            !["content-length", "cookie", "authorization"].iter().any(|left| name.eq_ignore_ascii_case(left))
        });
        call.url = next;
        payload = ureq_rustc::Payload::Nothing;
        hops += 1;
    }
}

pub struct Response {
    head: ureq_rustc::Head,
    raw: ureq_rustc::Response,
}

impl fmt::Debug for Response {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let head = &self.head;
        write!(to, "Response[status: {}, status_text: {}, url: {}]", head.status, self.status_text(), head.url)
    }
}

impl FromStr for Response {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        ureq_rustc::parse(text).map(Response::from_raw).map_err(transport)
    }
}

impl Response {
    pub fn new(status: u16, status_text: &str, body: &str) -> Result<Response, Error> {
        format!("HTTP/1.1 {status} {status_text}\r\n\r\n{body}").parse()
    }

    fn from_raw(raw: ureq_rustc::Response) -> Response {
        Response { head: raw.head(), raw }
    }

    pub fn get_url(&self) -> &str {
        &self.head.url
    }

    pub fn http_version(&self) -> &str {
        &self.head.http_version
    }

    pub fn status(&self) -> u16 {
        self.head.status
    }

    pub fn status_text(&self) -> &str {
        &self.head.status_text
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        let found = self.head.headers.iter().find(|(one, _)| one.eq_ignore_ascii_case(name));
        found.and_then(|(_, value)| value.as_deref())
    }

    pub fn headers_names(&self) -> Vec<String> {
        self.head.headers.iter().map(|(name, _)| name.clone()).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.header(name).is_some()
    }

    pub fn content_type(&self) -> &str {
        match self.header("content-type") {
            Some(whole) => whole.find(';').map(|at| &whole[..at]).unwrap_or(whole),
            None => "text/plain",
        }
    }

    pub fn into_reader(self) -> Box<dyn Read + Send + Sync + 'static> {
        Box::new(Body { raw: self.raw.into_reader() })
    }

    pub fn into_string(self) -> io::Result<String> {
        self.raw.into_string().map_err(io_error)
    }

    #[cfg(feature = "json")]
    pub fn into_json<T: serde::de::DeserializeOwned>(self) -> io::Result<T> {
        serde_json::from_reader(self.into_reader()).map_err(|why| {
            if why.io_error_kind() == Some(io::ErrorKind::TimedOut) {
                return io::Error::new(io::ErrorKind::TimedOut, why.to_string());
            }
            io::Error::new(io::ErrorKind::InvalidData, format!("Failed to read JSON: {why}"))
        })
    }
}

struct Body {
    raw: ureq_rustc::Reader,
}

impl Read for Body {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.raw.read(buffer).map_err(io_error)
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ErrorKind {
    InvalidUrl,
    UnknownScheme,
    Dns,
    InsecureRequestHttpsOnly,
    ConnectionFailed,
    TooManyRedirects,
    BadStatus,
    BadHeader,
    Io,
    InvalidProxyUrl,
    ProxyConnect,
    ProxyUnauthorized,
    HTTP,
}

/// In the order of the real enum, which gives the numbers.
const KINDS: [ErrorKind; 13] = [
    ErrorKind::InvalidUrl,
    ErrorKind::UnknownScheme,
    ErrorKind::Dns,
    ErrorKind::InsecureRequestHttpsOnly,
    ErrorKind::ConnectionFailed,
    ErrorKind::TooManyRedirects,
    ErrorKind::BadStatus,
    ErrorKind::BadHeader,
    ErrorKind::Io,
    ErrorKind::InvalidProxyUrl,
    ErrorKind::ProxyConnect,
    ErrorKind::ProxyUnauthorized,
    ErrorKind::HTTP,
];

impl fmt::Display for ErrorKind {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(match self {
            ErrorKind::InvalidUrl => "Bad URL",
            ErrorKind::UnknownScheme => "Unknown Scheme",
            ErrorKind::Dns => "Dns Failed",
            ErrorKind::InsecureRequestHttpsOnly => "Insecure request attempted with https_only set",
            ErrorKind::ConnectionFailed => "Connection Failed",
            ErrorKind::TooManyRedirects => "Too Many Redirects",
            ErrorKind::BadStatus => "Bad Status",
            ErrorKind::BadHeader => "Bad Header",
            ErrorKind::Io => "Network Error",
            ErrorKind::InvalidProxyUrl => "Malformed proxy",
            ErrorKind::ProxyConnect => "Proxy failed to connect",
            ErrorKind::ProxyUnauthorized => "Provided proxy credentials are incorrect",
            ErrorKind::HTTP => "HTTP status error",
        })
    }
}

#[derive(Debug)]
pub struct Transport {
    kind: ErrorKind,
    message: Option<String>,
    url: Option<String>,
    source: Option<io::Error>,
}

fn transport(why: ureq_rustc::Transport) -> Error {
    let kind = KINDS[usize::from(why.kind)];
    Transport::error(kind, why.message, why.url, why.source.map(io_error))
}

impl Transport {
    fn error(kind: ErrorKind, message: Option<String>, url: Option<String>, source: Option<io::Error>) -> Error {
        Error::Transport(Transport { kind, message, url, source })
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
}

impl fmt::Display for Transport {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(url) = &self.url {
            write!(to, "{url}: ")?;
        }
        write!(to, "{}", self.kind)?;
        if let Some(message) = &self.message {
            write!(to, ": {message}")?;
        }
        if let Some(source) = &self.source {
            write!(to, ": {source}")?;
        }
        Ok(())
    }
}

impl error::Error for Transport {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match &self.source {
            Some(source) => Some(source),
            None => None,
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Status(u16, Response),
    Transport(Transport),
}

impl Error {
    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::Status(_, _) => ErrorKind::HTTP,
            Error::Transport(transport) => transport.kind,
        }
    }

    pub fn into_transport(self) -> Option<Transport> {
        match self {
            Error::Status(_, _) => None,
            Error::Transport(transport) => Some(transport),
        }
    }

    pub fn into_response(self) -> Option<Response> {
        match self {
            Error::Status(_, response) => Some(response),
            Error::Transport(_) => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Status(status, response) => {
                write!(to, "{}: status code {}", response.get_url(), status)?;
                if let Some(original) = &response.head.from {
                    write!(to, " (redirected from {original})")?;
                }
                Ok(())
            }
            Error::Transport(transport) => write!(to, "{transport}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Error::Transport(transport) => error::Error::source(transport),
            Error::Status(_, _) => None,
        }
    }
}

impl From<Response> for Error {
    fn from(response: Response) -> Error {
        Error::Status(response.status(), response)
    }
}

impl From<io::Error> for Error {
    fn from(why: io::Error) -> Error {
        Transport::error(ErrorKind::Io, None, None, Some(why))
    }
}

impl From<Transport> for Error {
    fn from(transport: Transport) -> Error {
        Error::Transport(transport)
    }
}

pub trait OrAnyStatus {
    fn or_any_status(self) -> Result<Response, Transport>;
}

impl OrAnyStatus for Result<Response, Error> {
    fn or_any_status(self) -> Result<Response, Transport> {
        match self {
            Ok(response) => Ok(response),
            Err(Error::Status(_, response)) => Ok(response),
            Err(Error::Transport(transport)) => Err(transport),
        }
    }
}
