// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `ureq` 3 for a client of HTTP. `rustc` builds the real crate, and this calls it.
//!
//! The crate `http` does not build here, so `ureq::http` has only `Response`, `StatusCode`, `HeaderMap`,
//! `HeaderName`, `HeaderValue`, `Uri` and `Request` with its builder. Not here: proxies of your own, cookies,
//! middleware, a TLS setup of your own, resolvers and transports, `multipart`, `SendBody`, `ResponseExt`, the other
//! getters of a request and of a configuration. A body that is sent is a slice, a text or a `File`, and it goes to
//! memory before it goes out. A reader takes the body: nothing is left in it when the reader goes. An error
//! that a reader gives as an `io::Error` does not hold the `ureq::Error`: `Error::from` reads its text.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::marker::PhantomData;
use std::time::Duration;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Timeout {
    PerRead,
    PerWrite,
    Global,
    PerCall,
    Resolve,
    Connect,
    SendRequest,
    SendBody,
    Await100,
    RecvResponse,
    RecvBody,
}

const TIMEOUTS: [(Timeout, &str); 11] = [
    (Timeout::PerRead, "per read"),
    (Timeout::PerWrite, "per write"),
    (Timeout::Global, "global"),
    (Timeout::PerCall, "per call"),
    (Timeout::Resolve, "resolve"),
    (Timeout::Connect, "connect"),
    (Timeout::SendRequest, "send request"),
    (Timeout::SendBody, "send body"),
    (Timeout::Await100, "await 100"),
    (Timeout::RecvResponse, "receive response"),
    (Timeout::RecvBody, "receive body"),
];

impl fmt::Display for Timeout {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let found = TIMEOUTS.iter().find(|(one, _)| one == self);
        to.write_str(found.map_or("", |(_, name)| name))
    }
}

/// What the protocol did not take.
#[derive(Debug)]
pub struct Protocol(String);

impl fmt::Display for Protocol {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str(&self.0)
    }
}

impl std::error::Error for Protocol {}

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    StatusCode(u16),
    Http(http::Error),
    BadUri(String),
    Protocol(Protocol),
    Io(io::Error),
    Timeout(Timeout),
    HostNotFound,
    RedirectFailed,
    InvalidProxyUrl,
    ConnectionFailed,
    BodyExceedsLimit(u64),
    TooManyRedirects,
    RequireHttpsOnly(String),
    #[cfg(feature = "json")]
    Json(serde_json::Error),
    Other(Box<dyn std::error::Error + Send + Sync>),
}

impl Error {
    pub fn into_io(self) -> io::Error {
        match self {
            Error::Io(why) => why,
            other => io::Error::other(other),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::StatusCode(status) => write!(to, "http status: {status}"),
            Error::Http(why) => write!(to, "http: {why}"),
            Error::BadUri(why) => write!(to, "bad uri: {why}"),
            Error::Protocol(why) => write!(to, "protocol: {why}"),
            Error::Io(why) => write!(to, "io: {why}"),
            Error::Timeout(which) => write!(to, "timeout: {which}"),
            Error::HostNotFound => to.write_str("host not found"),
            Error::RedirectFailed => to.write_str("redirect failed"),
            Error::InvalidProxyUrl => to.write_str("invalid proxy url"),
            Error::ConnectionFailed => to.write_str("connection failed"),
            Error::BodyExceedsLimit(limit) => {
                write!(to, "the response body is larger than request limit: {limit}")
            }
            Error::TooManyRedirects => to.write_str("too many redirects"),
            Error::RequireHttpsOnly(why) => write!(to, "configured for https only: {why}"),
            #[cfg(feature = "json")]
            Error::Json(why) => write!(to, "json: {why}"),
            Error::Other(why) => write!(to, "{why}"),
        }
    }
}

impl std::error::Error for Error {}

/// An `io::Error` can't be looked into here, so an error that went through one comes back by its text.
impl From<io::Error> for Error {
    fn from(why: io::Error) -> Self {
        if why.kind() != io::ErrorKind::Other {
            return Error::Io(why);
        }
        let text = why.to_string();
        if let Some(name) = text.strip_prefix("timeout: ")
            && let Some((which, _)) = TIMEOUTS.iter().find(|(_, one)| *one == name)
        {
            return Error::Timeout(*which);
        }
        let limit = text.strip_prefix("the response body is larger than request limit: ");
        if let Some(Ok(limit)) = limit.map(str::parse) {
            return Error::BodyExceedsLimit(limit);
        }
        match text.as_str() {
            "host not found" => Error::HostNotFound,
            "connection failed" => Error::ConnectionFailed,
            "too many redirects" => Error::TooManyRedirects,
            _ => Error::Io(why),
        }
    }
}

impl From<http::Error> for Error {
    fn from(why: http::Error) -> Self {
        Error::Http(why)
    }
}

#[cfg(feature = "json")]
impl From<serde_json::Error> for Error {
    fn from(why: serde_json::Error) -> Self {
        Error::Json(why)
    }
}

fn error(why: ureq_rustc::Failure) -> Error {
    let text = why.text;
    match why.what {
        0 => Error::StatusCode(why.number as u16),
        1 => Error::Http(http::Error(text)),
        2 => Error::BadUri(text),
        3 => Error::Protocol(Protocol(text)),
        4 => Error::Io(io::Error::new(IO[usize::from(why.io)], text)),
        5 => {
            let found = TIMEOUTS.iter().find(|(_, name)| *name == text);
            Error::Timeout(found.map_or(Timeout::Global, |(one, _)| *one))
        }
        6 => Error::HostNotFound,
        7 => Error::RedirectFailed,
        8 => Error::InvalidProxyUrl,
        9 => Error::ConnectionFailed,
        10 => Error::BodyExceedsLimit(why.number),
        11 => Error::TooManyRedirects,
        13 => Error::RequireHttpsOnly(text),
        _ => Error::Other(text.into()),
    }
}

pub mod config {
    use std::marker::PhantomData;
    use std::time::Duration;

    use crate::typestate::{AgentScope, RequestScope};
    use crate::{Agent, RequestBuilder};

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum IpFamily {
        Any,
        Ipv4Only,
        Ipv6Only,
    }

    #[derive(Debug, Clone, Default)]
    pub enum AutoHeaderValue {
        None,
        #[default]
        Default,
        Provided(std::sync::Arc<String>),
    }

    impl From<&str> for AutoHeaderValue {
        fn from(value: &str) -> Self {
            match value {
                "" => AutoHeaderValue::None,
                _ => AutoHeaderValue::Provided(std::sync::Arc::new(value.to_string())),
            }
        }
    }

    impl From<String> for AutoHeaderValue {
        fn from(value: String) -> Self {
            AutoHeaderValue::from(value.as_str())
        }
    }

    pub struct Config(pub(crate) ureq_rustc::Settings);

    impl Config {
        pub fn builder() -> ConfigBuilder<AgentScope> {
            ConfigBuilder { settings: unset(), scope: AgentScope(PhantomData) }
        }

        pub fn new_agent(&self) -> Agent {
            Agent { raw: ureq_rustc::Agent::new(&self.0) }
        }
    }

    impl From<Config> for Agent {
        fn from(config: Config) -> Agent {
            config.new_agent()
        }
    }

    pub(crate) fn unset() -> ureq_rustc::Settings {
        ureq_rustc::Settings {
            timeout_global: None,
            timeout_per_call: None,
            timeout_resolve: None,
            timeout_connect: None,
            timeout_send_request: None,
            timeout_send_body: None,
            timeout_recv_response: None,
            timeout_recv_body: None,
            http_status_as_error: None,
            https_only: None,
            max_redirects: None,
            max_redirects_will_error: None,
            ip_family: None,
            user_agent: None,
        }
    }

    pub struct ConfigBuilder<S> {
        pub(crate) settings: ureq_rustc::Settings,
        pub(crate) scope: S,
    }

    impl<S> ConfigBuilder<S> {
        pub fn timeout_global(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_global = Some(limit);
            self
        }

        pub fn timeout_per_call(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_per_call = Some(limit);
            self
        }

        pub fn timeout_resolve(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_resolve = Some(limit);
            self
        }

        pub fn timeout_connect(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_connect = Some(limit);
            self
        }

        pub fn timeout_send_request(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_send_request = Some(limit);
            self
        }

        pub fn timeout_send_body(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_send_body = Some(limit);
            self
        }

        pub fn timeout_recv_response(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_recv_response = Some(limit);
            self
        }

        pub fn timeout_recv_body(mut self, limit: Option<Duration>) -> Self {
            self.settings.timeout_recv_body = Some(limit);
            self
        }

        pub fn http_status_as_error(mut self, on: bool) -> Self {
            self.settings.http_status_as_error = Some(on);
            self
        }

        pub fn https_only(mut self, on: bool) -> Self {
            self.settings.https_only = Some(on);
            self
        }

        pub fn max_redirects(mut self, count: u32) -> Self {
            self.settings.max_redirects = Some(count);
            self
        }

        pub fn max_redirects_will_error(mut self, on: bool) -> Self {
            self.settings.max_redirects_will_error = Some(on);
            self
        }

        pub fn ip_family(mut self, family: IpFamily) -> Self {
            self.settings.ip_family = Some(match family {
                IpFamily::Any => 0,
                IpFamily::Ipv4Only => 1,
                IpFamily::Ipv6Only => 2,
            });
            self
        }

        pub fn user_agent(mut self, name: impl Into<AutoHeaderValue>) -> Self {
            self.settings.user_agent = match name.into() {
                AutoHeaderValue::None => Some(None),
                AutoHeaderValue::Default => None,
                AutoHeaderValue::Provided(name) => Some(Some(name.to_string())),
            };
            self
        }
    }

    impl ConfigBuilder<AgentScope> {
        pub fn build(self) -> Config {
            Config(self.settings)
        }
    }

    impl<B> ConfigBuilder<RequestScope<B>> {
        pub fn build(self) -> RequestBuilder<B> {
            let mut request = self.scope.0;
            request.call.settings = self.settings;
            request
        }
    }
}

pub mod typestate {
    use std::marker::PhantomData;

    pub struct WithoutBody;
    pub struct WithBody;
    pub struct AgentScope(pub(crate) PhantomData<()>);
    pub struct RequestScope<B>(pub(crate) crate::RequestBuilder<B>);
}

use config::{Config, ConfigBuilder};
use typestate::{AgentScope, RequestScope, WithBody, WithoutBody};

#[derive(Clone)]
pub struct Agent {
    raw: ureq_rustc::Agent,
}

impl fmt::Debug for Agent {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Agent(..)")
    }
}

impl Agent {
    pub fn config_builder() -> ConfigBuilder<AgentScope> {
        Config::builder()
    }

    pub fn new_with_defaults() -> Agent {
        Agent::config_builder().build().new_agent()
    }

    pub fn new_with_config(config: Config) -> Agent {
        config.new_agent()
    }

    fn start<B>(&self, method: &str, uri: String) -> RequestBuilder<B> {
        let call = ureq_rustc::Call {
            method: method.to_string(),
            uri,
            headers: Vec::new(),
            query: Vec::new(),
            settings: config::unset(),
            direct: false,
        };
        RequestBuilder { agent: self.clone(), call, body: PhantomData }
    }

    pub fn get(&self, uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
        self.start("GET", uri.into_uri())
    }

    pub fn head(&self, uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
        self.start("HEAD", uri.into_uri())
    }

    pub fn delete(&self, uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
        self.start("DELETE", uri.into_uri())
    }

    pub fn options(&self, uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
        self.start("OPTIONS", uri.into_uri())
    }

    pub fn post(&self, uri: impl IntoUri) -> RequestBuilder<WithBody> {
        self.start("POST", uri.into_uri())
    }

    pub fn put(&self, uri: impl IntoUri) -> RequestBuilder<WithBody> {
        self.start("PUT", uri.into_uri())
    }

    pub fn patch(&self, uri: impl IntoUri) -> RequestBuilder<WithBody> {
        self.start("PATCH", uri.into_uri())
    }

    pub fn run<S: AsSendBody>(&self, request: http::Request<S>) -> Result<http::Response<Body>, Error> {
        let (method, uri, headers, body) = request.into_parts();
        let call = ureq_rustc::Call {
            method,
            uri,
            headers,
            query: Vec::new(),
            settings: config::unset(),
            direct: true,
        };
        answer(&self.raw, &call, &body.payload()?)
    }
}

fn answer(
    agent: &ureq_rustc::Agent,
    call: &ureq_rustc::Call,
    payload: &ureq_rustc::Payload,
) -> Result<http::Response<Body>, Error> {
    let raw = agent.run(call, payload).map_err(error)?;
    let head = raw.head();
    let body = Body {
        raw: raw.into_body(),
        content_length: head.content_length,
        mime_type: head.mime_type,
        charset: head.charset,
    };
    Ok(http::Response::new_from(head.status, head.headers, body))
}

pub fn agent() -> Agent {
    Agent::new_with_defaults()
}

pub fn run<S: AsSendBody>(request: http::Request<S>) -> Result<http::Response<Body>, Error> {
    agent().run(request)
}

pub fn get(uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
    agent().get(uri)
}

pub fn head(uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
    agent().head(uri)
}

pub fn delete(uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
    agent().delete(uri)
}

pub fn options(uri: impl IntoUri) -> RequestBuilder<WithoutBody> {
    agent().options(uri)
}

pub fn post(uri: impl IntoUri) -> RequestBuilder<WithBody> {
    agent().post(uri)
}

pub fn put(uri: impl IntoUri) -> RequestBuilder<WithBody> {
    agent().put(uri)
}

pub fn patch(uri: impl IntoUri) -> RequestBuilder<WithBody> {
    agent().patch(uri)
}

/// What names the target of a request.
pub trait IntoUri {
    fn into_uri(self) -> String;
}

impl IntoUri for &str {
    fn into_uri(self) -> String {
        self.to_string()
    }
}

impl IntoUri for String {
    fn into_uri(self) -> String {
        self
    }
}

impl IntoUri for &String {
    fn into_uri(self) -> String {
        self.clone()
    }
}

impl IntoUri for http::Uri {
    fn into_uri(self) -> String {
        self.0
    }
}

/// What can be the name or the value of a header, or a part of a query or of a form.
pub trait Text {
    fn text(&self) -> &str;
}

impl Text for &str {
    fn text(&self) -> &str {
        self
    }
}

impl Text for String {
    fn text(&self) -> &str {
        self
    }
}

impl Text for &String {
    fn text(&self) -> &str {
        self
    }
}

pub trait AsSendBody {
    #[doc(hidden)]
    fn payload(self) -> io::Result<ureq_rustc::Payload>;
}

impl AsSendBody for () {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Nothing)
    }
}

impl AsSendBody for &[u8] {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.to_vec()))
    }
}

impl<const N: usize> AsSendBody for &[u8; N] {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.to_vec()))
    }
}

impl AsSendBody for Vec<u8> {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self))
    }
}

impl AsSendBody for &Vec<u8> {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.clone()))
    }
}

impl AsSendBody for &str {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.as_bytes().to_vec()))
    }
}

impl AsSendBody for String {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.into_bytes()))
    }
}

impl AsSendBody for &String {
    fn payload(self) -> io::Result<ureq_rustc::Payload> {
        Ok(ureq_rustc::Payload::Bytes(self.as_bytes().to_vec()))
    }
}

impl AsSendBody for File {
    fn payload(mut self) -> io::Result<ureq_rustc::Payload> {
        let mut data = Vec::new();
        self.read_to_end(&mut data)?;
        Ok(ureq_rustc::Payload::Bytes(data))
    }
}

pub struct RequestBuilder<B> {
    agent: Agent,
    call: ureq_rustc::Call,
    body: PhantomData<B>,
}

impl<B> RequestBuilder<B> {
    pub fn header(mut self, name: impl Text, value: impl Text) -> Self {
        self.call.headers.push((name.text().to_string(), value.text().as_bytes().to_vec()));
        self
    }

    pub fn content_type(self, value: impl Text) -> Self {
        self.header("content-type", value)
    }

    pub fn query(mut self, name: impl Text, value: impl Text) -> Self {
        self.call.query.push((name.text().to_string(), value.text().to_string()));
        self
    }

    pub fn config(mut self) -> ConfigBuilder<RequestScope<B>> {
        let settings = std::mem::replace(&mut self.call.settings, config::unset());
        ConfigBuilder { settings, scope: RequestScope(self) }
    }

    fn finish(self, payload: ureq_rustc::Payload) -> Result<http::Response<Body>, Error> {
        answer(&self.agent.raw, &self.call, &payload)
    }
}

impl RequestBuilder<WithoutBody> {
    pub fn call(self) -> Result<http::Response<Body>, Error> {
        self.finish(ureq_rustc::Payload::Nothing)
    }
}

impl RequestBuilder<WithBody> {
    pub fn send(self, data: impl AsSendBody) -> Result<http::Response<Body>, Error> {
        let payload = data.payload()?;
        self.finish(payload)
    }

    pub fn send_empty(self) -> Result<http::Response<Body>, Error> {
        self.finish(ureq_rustc::Payload::Bytes(Vec::new()))
    }

    pub fn send_form<I, K, V>(self, pairs: I) -> Result<http::Response<Body>, Error>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Text,
        V: Text,
    {
        let pairs = pairs.into_iter().map(|(k, v)| (k.text().to_string(), v.text().to_string())).collect();
        self.finish(ureq_rustc::Payload::Form(pairs))
    }

    #[cfg(feature = "json")]
    pub fn send_json(self, data: impl serde::Serialize) -> Result<http::Response<Body>, Error> {
        let data = serde_json::to_vec_pretty(&data)?;
        self.finish(ureq_rustc::Payload::Json(data))
    }
}

const MAX_BODY_SIZE: u64 = 10 * 1024 * 1024;

pub struct Body {
    raw: ureq_rustc::Body,
    content_length: Option<u64>,
    mime_type: Option<String>,
    charset: Option<String>,
}

impl fmt::Debug for Body {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.write_str("Body")
    }
}

enum Source<'a> {
    Borrowed(&'a mut Body),
    Owned(Body),
}

impl Source<'_> {
    fn body(&mut self) -> &mut Body {
        match self {
            Source::Borrowed(body) => body,
            Source::Owned(body) => body,
        }
    }
}

impl Body {
    pub fn content_length(&self) -> Option<u64> {
        self.content_length
    }

    pub fn mime_type(&self) -> Option<&str> {
        self.mime_type.as_deref()
    }

    pub fn charset(&self) -> Option<&str> {
        self.charset.as_deref()
    }

    pub fn with_config(&mut self) -> BodyWithConfig<'_> {
        BodyWithConfig { source: Source::Borrowed(self), limit: u64::MAX, lossy: false }
    }

    pub fn into_with_config(self) -> BodyWithConfig<'static> {
        BodyWithConfig { source: Source::Owned(self), limit: u64::MAX, lossy: false }
    }

    pub fn as_reader(&mut self) -> BodyReader<'_> {
        self.with_config().reader()
    }

    pub fn into_reader(self) -> BodyReader<'static> {
        self.into_with_config().reader()
    }

    pub fn read_to_string(&mut self) -> Result<String, Error> {
        self.with_config().limit(MAX_BODY_SIZE).lossy_utf8(true).read_to_string()
    }

    pub fn read_to_vec(&mut self) -> Result<Vec<u8>, Error> {
        self.with_config().limit(MAX_BODY_SIZE).read_to_vec()
    }

    #[cfg(feature = "json")]
    pub fn read_json<T: serde::de::DeserializeOwned>(&mut self) -> Result<T, Error> {
        self.with_config().limit(MAX_BODY_SIZE).read_json()
    }
}

pub struct BodyWithConfig<'a> {
    source: Source<'a>,
    limit: u64,
    lossy: bool,
}

impl<'a> BodyWithConfig<'a> {
    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = limit;
        self
    }

    pub fn lossy_utf8(mut self, lossy: bool) -> Self {
        self.lossy = lossy;
        self
    }

    pub fn reader(mut self) -> BodyReader<'a> {
        let (limit, lossy) = (self.limit, self.lossy);
        BodyReader { raw: self.source.body().raw.reader(limit, lossy), of: PhantomData }
    }

    pub fn read_to_string(mut self) -> Result<String, Error> {
        let (limit, lossy) = (self.limit, self.lossy);
        self.source.body().raw.text(limit, lossy).map_err(error)
    }

    pub fn read_to_vec(mut self) -> Result<Vec<u8>, Error> {
        let limit = self.limit;
        self.source.body().raw.bytes(limit).map_err(error)
    }

    #[cfg(feature = "json")]
    pub fn read_json<T: serde::de::DeserializeOwned>(mut self) -> Result<T, Error> {
        let length = self.source.body().content_length;
        if length.is_some_and(|length| length <= self.limit / 3) {
            return Ok(serde_json::from_slice(&self.read_to_vec()?)?);
        }
        Ok(serde_json::from_reader(self.reader())?)
    }
}

pub struct BodyReader<'a> {
    raw: ureq_rustc::Reader,
    of: PhantomData<&'a mut ()>,
}

impl Read for BodyReader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.raw.read(buffer).map_err(|why| error(why).into_io())
    }
}

pub mod http {
    use std::fmt;

    use crate::Text;

    #[derive(Debug)]
    pub struct Error(pub(crate) String);

    impl fmt::Display for Error {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            to.write_str(&self.0)
        }
    }

    impl std::error::Error for Error {}

    #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct StatusCode(u16);

    const REASONS: [(u16, &str); 40] = [
        (100, "Continue"),
        (101, "Switching Protocols"),
        (200, "OK"),
        (201, "Created"),
        (202, "Accepted"),
        (203, "Non Authoritative Information"),
        (204, "No Content"),
        (205, "Reset Content"),
        (206, "Partial Content"),
        (300, "Multiple Choices"),
        (301, "Moved Permanently"),
        (302, "Found"),
        (303, "See Other"),
        (304, "Not Modified"),
        (307, "Temporary Redirect"),
        (308, "Permanent Redirect"),
        (400, "Bad Request"),
        (401, "Unauthorized"),
        (402, "Payment Required"),
        (403, "Forbidden"),
        (404, "Not Found"),
        (405, "Method Not Allowed"),
        (406, "Not Acceptable"),
        (408, "Request Timeout"),
        (409, "Conflict"),
        (410, "Gone"),
        (411, "Length Required"),
        (412, "Precondition Failed"),
        (413, "Payload Too Large"),
        (415, "Unsupported Media Type"),
        (416, "Range Not Satisfiable"),
        (417, "Expectation Failed"),
        (422, "Unprocessable Entity"),
        (429, "Too Many Requests"),
        (500, "Internal Server Error"),
        (501, "Not Implemented"),
        (502, "Bad Gateway"),
        (503, "Service Unavailable"),
        (504, "Gateway Timeout"),
        (505, "HTTP Version Not Supported"),
    ];

    impl StatusCode {
        pub const OK: StatusCode = StatusCode(200);
        pub const CREATED: StatusCode = StatusCode(201);
        pub const NO_CONTENT: StatusCode = StatusCode(204);
        pub const PARTIAL_CONTENT: StatusCode = StatusCode(206);
        pub const NOT_MODIFIED: StatusCode = StatusCode(304);
        pub const BAD_REQUEST: StatusCode = StatusCode(400);
        pub const UNAUTHORIZED: StatusCode = StatusCode(401);
        pub const FORBIDDEN: StatusCode = StatusCode(403);
        pub const NOT_FOUND: StatusCode = StatusCode(404);
        pub const TOO_MANY_REQUESTS: StatusCode = StatusCode(429);
        pub const INTERNAL_SERVER_ERROR: StatusCode = StatusCode(500);

        pub fn as_u16(&self) -> u16 {
            self.0
        }

        pub fn canonical_reason(&self) -> Option<&'static str> {
            REASONS.iter().find(|(code, _)| *code == self.0).map(|(_, reason)| *reason)
        }

        pub fn is_informational(&self) -> bool {
            (100..200).contains(&self.0)
        }

        pub fn is_success(&self) -> bool {
            (200..300).contains(&self.0)
        }

        pub fn is_redirection(&self) -> bool {
            (300..400).contains(&self.0)
        }

        pub fn is_client_error(&self) -> bool {
            (400..500).contains(&self.0)
        }

        pub fn is_server_error(&self) -> bool {
            (500..600).contains(&self.0)
        }
    }

    impl PartialEq<u16> for StatusCode {
        fn eq(&self, other: &u16) -> bool {
            self.0 == *other
        }
    }

    impl fmt::Debug for StatusCode {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(to, "{}", self.0)
        }
    }

    impl fmt::Display for StatusCode {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(to, "{} {}", self.0, self.canonical_reason().unwrap_or("<unknown status code>"))
        }
    }

    /// A name of a header, in lower case.
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct HeaderName(String);

    impl HeaderName {
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    impl fmt::Display for HeaderName {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            to.write_str(&self.0)
        }
    }

    #[derive(Clone, PartialEq, Eq, Hash)]
    pub struct HeaderValue(Vec<u8>);

    #[derive(Debug)]
    pub struct ToStrError;

    impl fmt::Display for ToStrError {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            to.write_str("failed to convert header to a str")
        }
    }

    impl std::error::Error for ToStrError {}

    impl HeaderValue {
        pub fn to_str(&self) -> Result<&str, ToStrError> {
            if self.0.iter().all(|&byte| byte == b'\t' || (32..127).contains(&byte)) {
                std::str::from_utf8(&self.0).map_err(|_| ToStrError)
            } else {
                Err(ToStrError)
            }
        }

        pub fn as_bytes(&self) -> &[u8] {
            &self.0
        }
    }

    impl fmt::Debug for HeaderValue {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(to, "\"{}\"", self.0.escape_ascii())
        }
    }

    #[derive(Debug, Clone, Default)]
    pub struct HeaderMap(Vec<(HeaderName, HeaderValue)>);

    impl HeaderMap {
        pub fn get(&self, name: impl Text) -> Option<&HeaderValue> {
            let found = self.0.iter().find(|(one, _)| one.0.eq_ignore_ascii_case(name.text()));
            found.map(|(_, value)| value)
        }

        pub fn contains_key(&self, name: impl Text) -> bool {
            self.get(name).is_some()
        }

        pub fn iter(&self) -> impl Iterator<Item = (&HeaderName, &HeaderValue)> {
            self.0.iter().map(|(name, value)| (name, value))
        }

        pub fn len(&self) -> usize {
            self.0.len()
        }

        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct Uri(pub(crate) String);

    impl fmt::Display for Uri {
        fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
            to.write_str(&self.0)
        }
    }

    #[derive(Debug)]
    pub struct Response<T> {
        status: StatusCode,
        headers: HeaderMap,
        body: T,
    }

    impl<T> Response<T> {
        pub(crate) fn new_from(status: u16, headers: Vec<(String, Vec<u8>)>, body: T) -> Self {
            let headers = headers.into_iter().map(|(name, value)| (HeaderName(name), HeaderValue(value))).collect();
            Response { status: StatusCode(status), headers: HeaderMap(headers), body }
        }

        pub fn status(&self) -> StatusCode {
            self.status
        }

        pub fn headers(&self) -> &HeaderMap {
            &self.headers
        }

        pub fn body(&self) -> &T {
            &self.body
        }

        pub fn body_mut(&mut self) -> &mut T {
            &mut self.body
        }

        pub fn into_body(self) -> T {
            self.body
        }
    }

    pub struct Request<T> {
        method: String,
        uri: String,
        headers: Vec<(String, Vec<u8>)>,
        body: T,
    }

    impl Request<()> {
        pub fn builder() -> Builder {
            Builder { method: "GET".to_string(), uri: "/".to_string(), headers: Vec::new() }
        }
    }

    impl<T> Request<T> {
        pub(crate) fn into_parts(self) -> (String, String, Vec<(String, Vec<u8>)>, T) {
            (self.method, self.uri, self.headers, self.body)
        }

        pub fn body(&self) -> &T {
            &self.body
        }
    }

    pub struct Builder {
        method: String,
        uri: String,
        headers: Vec<(String, Vec<u8>)>,
    }

    impl Builder {
        pub fn method(mut self, method: impl Text) -> Builder {
            self.method = method.text().to_string();
            self
        }

        pub fn uri(mut self, uri: impl crate::IntoUri) -> Builder {
            self.uri = uri.into_uri();
            self
        }

        pub fn header(mut self, name: impl Text, value: impl Text) -> Builder {
            self.headers.push((name.text().to_string(), value.text().as_bytes().to_vec()));
            self
        }

        pub fn body<T>(self, body: T) -> Result<Request<T>, Error> {
            let Builder { method, uri, headers } = self;
            match ureq_rustc::refused(&method, &uri, headers.clone()) {
                Some(why) => Err(Error(why)),
                None => Ok(Request { method, uri, headers, body }),
            }
        }
    }
}
