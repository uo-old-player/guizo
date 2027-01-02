// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `ureq` 3 calls.

use std::io::{self, Read};
use std::time::Duration;

use ureq::config::{AutoHeaderValue, IpFamily};
use ureq::http;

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

/// A `ureq::Error` as plain data. The front has the same numbers.
pub struct Failure {
    pub what: u8,
    pub number: u64,
    pub text: String,
    pub io: u8,
}

fn failure(why: &ureq::Error) -> Failure {
    use ureq::Error as E;
    let (what, number, text) = match why {
        E::StatusCode(status) => (0, u64::from(*status), String::new()),
        E::Http(why) => (1, 0, why.to_string()),
        E::BadUri(text) => (2, 0, text.clone()),
        E::Protocol(why) => (3, 0, why.to_string()),
        E::Io(why) => return io_failure(why),
        E::Timeout(which) => (5, 0, which.to_string()),
        E::HostNotFound => (6, 0, String::new()),
        E::RedirectFailed => (7, 0, String::new()),
        E::InvalidProxyUrl => (8, 0, String::new()),
        E::ConnectionFailed => (9, 0, String::new()),
        E::BodyExceedsLimit(limit) => (10, *limit, String::new()),
        E::TooManyRedirects => (11, 0, String::new()),
        E::RequireHttpsOnly(text) => (13, 0, text.clone()),
        other => (12, 0, other.to_string()),
    };
    Failure { what, number, text, io: 0 }
}

fn io_failure(why: &io::Error) -> Failure {
    if let Some(inner) = why.get_ref().and_then(|inner| inner.downcast_ref::<ureq::Error>()) {
        return failure(inner);
    }
    let io = IO.iter().position(|kind| *kind == why.kind()).unwrap_or(0) as u8;
    Failure { what: 4, number: 0, text: why.to_string(), io }
}

/// What was set of a configuration. `None` leaves what was there.
pub struct Settings {
    pub timeout_global: Option<Option<Duration>>,
    pub timeout_per_call: Option<Option<Duration>>,
    pub timeout_resolve: Option<Option<Duration>>,
    pub timeout_connect: Option<Option<Duration>>,
    pub timeout_send_request: Option<Option<Duration>>,
    pub timeout_send_body: Option<Option<Duration>>,
    pub timeout_recv_response: Option<Option<Duration>>,
    pub timeout_recv_body: Option<Option<Duration>>,
    pub http_status_as_error: Option<bool>,
    pub https_only: Option<bool>,
    pub max_redirects: Option<u32>,
    pub max_redirects_will_error: Option<bool>,
    /// 0 any, 1 IPv4 only, 2 IPv6 only.
    pub ip_family: Option<u8>,
    /// `Some(None)` sends none.
    pub user_agent: Option<Option<String>>,
}

macro_rules! settle {
    ($builder:expr, $settings:expr) => {{
        let settings: &Settings = $settings;
        let mut builder = $builder;
        macro_rules! set {
            ($name:ident) => {
                if let Some(value) = settings.$name {
                    builder = builder.$name(value);
                }
            };
        }
        set!(timeout_global);
        set!(timeout_per_call);
        set!(timeout_resolve);
        set!(timeout_connect);
        set!(timeout_send_request);
        set!(timeout_send_body);
        set!(timeout_recv_response);
        set!(timeout_recv_body);
        set!(http_status_as_error);
        set!(https_only);
        set!(max_redirects);
        set!(max_redirects_will_error);
        if let Some(family) = settings.ip_family {
            builder = builder.ip_family(match family {
                1 => IpFamily::Ipv4Only,
                2 => IpFamily::Ipv6Only,
                _ => IpFamily::Any,
            });
        }
        if let Some(name) = &settings.user_agent {
            builder = builder.user_agent(match name {
                Some(name) => AutoHeaderValue::from(name.as_str()),
                None => AutoHeaderValue::None,
            });
        }
        builder.build()
    }};
}

pub struct Call {
    pub method: String,
    pub uri: String,
    pub headers: Vec<(String, Vec<u8>)>,
    pub query: Vec<(String, String)>,
    pub settings: Settings,
    /// A request of the crate `http`, for `Agent::run`.
    pub direct: bool,
}

pub enum Payload {
    Nothing,
    Bytes(Vec<u8>),
    Form(Vec<(String, String)>),
    Json(Vec<u8>),
}

type Answer = Result<http::Response<ureq::Body>, ureq::Error>;

fn dressed<B>(mut builder: ureq::RequestBuilder<B>, call: &Call) -> ureq::RequestBuilder<B> {
    for (name, value) in &call.headers {
        builder = builder.header(name.as_str(), &value[..]);
    }
    for (name, value) in &call.query {
        builder = builder.query(name, value);
    }
    settle!(builder.config(), &call.settings)
}

fn without_body(builder: ureq::RequestBuilder<ureq::typestate::WithoutBody>, call: &Call) -> Answer {
    dressed(builder, call).call()
}

fn with_body(builder: ureq::RequestBuilder<ureq::typestate::WithBody>, call: &Call, payload: &Payload) -> Answer {
    let mut builder = dressed(builder, call);
    match payload {
        Payload::Nothing => builder.send_empty(),
        Payload::Bytes(data) => builder.send(&data[..]),
        Payload::Form(pairs) => builder.send_form(pairs.iter().map(|(k, v)| (k.as_str(), v.as_str()))),
        Payload::Json(data) => {
            if !call.headers.iter().any(|(name, _)| name.eq_ignore_ascii_case("content-type")) {
                builder = builder.content_type("application/json; charset=utf-8");
            }
            builder.send(&data[..])
        }
    }
}

fn by_request(agent: &ureq::Agent, call: &Call, payload: &Payload) -> Answer {
    let mut builder = http::Request::builder().method(call.method.as_str()).uri(call.uri.as_str());
    for (name, value) in &call.headers {
        builder = builder.header(name.as_str(), &value[..]);
    }
    match payload {
        Payload::Nothing => agent.run(settle!(agent.configure_request(builder.body(())?), &call.settings)),
        Payload::Bytes(data) | Payload::Json(data) => {
            agent.run(settle!(agent.configure_request(builder.body(data.clone())?), &call.settings))
        }
        Payload::Form(_) => unreachable!("a form is not sent by Agent::run"),
    }
}

/// Why the crate `http` does not take these parts of a request, if it does not.
pub fn refused(method: &str, uri: &str, headers: Vec<(String, Vec<u8>)>) -> Option<String> {
    let mut builder = http::Request::builder().method(method).uri(uri);
    for (name, value) in &headers {
        builder = builder.header(name.as_str(), &value[..]);
    }
    builder.body(()).err().map(|why| why.to_string())
}

#[derive(Clone)]
pub struct Agent(ureq::Agent);

impl Agent {
    pub fn new(settings: &Settings) -> Agent {
        let config = settle!(ureq::Agent::config_builder(), settings);
        Agent(config.into())
    }

    pub fn run(&self, call: &Call, payload: &Payload) -> Result<Response, Failure> {
        let agent = &self.0;
        let uri = call.uri.as_str();
        let empty = matches!(payload, Payload::Nothing);
        let done = match call.method.as_str() {
            _ if call.direct => by_request(agent, call, payload),
            "GET" if empty => without_body(agent.get(uri), call),
            "HEAD" if empty => without_body(agent.head(uri), call),
            "DELETE" if empty => without_body(agent.delete(uri), call),
            "OPTIONS" if empty => without_body(agent.options(uri), call),
            "POST" => with_body(agent.post(uri), call, payload),
            "PUT" => with_body(agent.put(uri), call, payload),
            "PATCH" => with_body(agent.patch(uri), call, payload),
            _ => by_request(agent, call, payload),
        };
        done.map(Response).map_err(|why| failure(&why))
    }
}

/// What a response says before its body.
pub struct Head {
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub content_length: Option<u64>,
    pub mime_type: Option<String>,
    pub charset: Option<String>,
}

pub struct Response(http::Response<ureq::Body>);

impl Response {
    pub fn head(&self) -> Head {
        let headers = self.0.headers().iter();
        let body = self.0.body();
        Head {
            status: self.0.status().as_u16(),
            headers: headers.map(|(name, value)| (name.to_string(), value.as_bytes().to_vec())).collect(),
            content_length: body.content_length(),
            mime_type: body.mime_type().map(String::from),
            charset: body.charset().map(String::from),
        }
    }

    pub fn into_body(self) -> Body {
        Body(Some(self.0.into_body()))
    }
}

/// The body, until a reader takes it.
pub struct Body(Option<ureq::Body>);

impl Body {
    pub fn text(&mut self, limit: u64, lossy: bool) -> Result<String, Failure> {
        let Some(body) = &mut self.0 else {
            return Ok(String::new());
        };
        body.with_config().limit(limit).lossy_utf8(lossy).read_to_string().map_err(|why| failure(&why))
    }

    pub fn bytes(&mut self, limit: u64) -> Result<Vec<u8>, Failure> {
        let Some(body) = &mut self.0 else {
            return Ok(Vec::new());
        };
        body.with_config().limit(limit).read_to_vec().map_err(|why| failure(&why))
    }

    pub fn reader(&mut self, limit: u64, lossy: bool) -> Reader {
        let reader: Box<dyn Read + Send + Sync> = match self.0.take() {
            Some(body) => Box::new(body.into_with_config().limit(limit).lossy_utf8(lossy).reader()),
            None => Box::new(io::empty()),
        };
        Reader(reader)
    }
}

pub struct Reader(Box<dyn Read + Send + Sync>);

impl Reader {
    pub fn read(&mut self, buffer: &mut [u8]) -> Result<usize, Failure> {
        self.0.read(buffer).map_err(|why| io_failure(&why))
    }
}
