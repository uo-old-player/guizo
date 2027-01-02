// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `client` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! Redirects (RFC 9110 section 15.4), for a caller that asks for them. `crate::send` follows none: a server can lead a
//! client that follows blindly to a place that the caller never named, an address inside of its network, say. `follow`
//! asks the caller about each place before anything is sent there.
//!
//! What it keeps, tested in `tests/redirect.rs` and, against the server of Node, in `tests/node.rs`:
//! - 303 turns any method but HEAD into GET without a body, and 301 and 302 do so with POST, as browsers do. 307 and
//!   308 keep the method and the body. Every other status is an answer to give back, and so is a 3xx with no
//!   `Location`;
//! - `Authorization`, `Cookie` and `Proxy-Authorization` go to the same scheme, host and port only;
//! - no redirect leads from `https://` to `http://`;
//! - one deadline, `Options.timeout`, is for all of it.

use crate::h2::place;
use crate::request::Request;
use crate::url::Url;
use crate::{send, Error, Options, Response};
use std::time::Instant;

/// The last answer, and where it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    pub response: Response,
    pub url: Url,
    /// How many redirects led there.
    pub redirects: usize,
}

/// Sends `request`, and goes where the answers lead, `most` times at most. `may_go` says for each place whether to go
/// there. If it says no, the redirect itself is the answer.
pub fn follow(request: &Request, options: &Options, most: usize, may_go: impl Fn(&Url) -> bool) -> Result<Followed, Error> {
    let deadline = Instant::now().checked_add(options.timeout).ok_or(Error::BadRequest("the timeout is too long"))?;
    let mut request = request.clone();
    let mut redirects = 0;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(Error::Timeout);
        }
        let response = send(&request, &Options { timeout: left, ..options.clone() })?;
        let next = next(&request, &response)?.filter(|next| may_go(next.url()));
        let Some(next) = next else { return Ok(Followed { response, url: request.url().clone(), redirects }) };
        if redirects == most {
            return Err(Error::TooLarge("the redirects"));
        }
        redirects += 1;
        request = next;
    }
}

/// The request that `response` asks for in the place of `request`, or `None` when it asks for none.
pub fn next(request: &Request, response: &Response) -> Result<Option<Request>, Error> {
    let Some(location) = response.header("location") else { return Ok(None) };
    let method = request.method();
    let (method, body) = match response.status {
        301 | 302 if method == "POST" => ("GET", false),
        303 if method != "HEAD" => ("GET", false),
        301 | 302 | 303 | 307 | 308 => (method, true),
        _ => return Ok(None),
    };
    let url = join(request.url(), location)?;
    if request.url().secure && !url.secure {
        return Err(Error::BadUrl("a redirect from https:// to http://"));
    }
    let same = place(request.url()) == place(&url);
    Ok(Some(request.moved(method, url, body, same)))
}

/// Where `reference` leads from `base` (RFC 3986 section 5.2). A scheme other than `http` and `https` is refused.
pub fn join(base: &Url, reference: &str) -> Result<Url, Error> {
    let scheme = if base.secure { "https" } else { "http" };
    let reference = reference.split('#').next().unwrap_or("");
    let colon = reference.find([':', '/', '?']).filter(|at| reference.as_bytes()[*at] == b':');
    if colon.is_some() {
        return Url::parse(reference).map(tidy);
    }
    if let Some(rest) = reference.strip_prefix("//") {
        return Url::parse(&format!("{scheme}://{rest}")).map(tidy);
    }
    let path = parts(&base.target).0;
    let target = if reference.is_empty() {
        base.target.clone()
    } else if reference.starts_with('/') {
        reference.to_string()
    } else if reference.starts_with('?') {
        format!("{path}{reference}")
    } else {
        let folder = path.rfind('/').map_or("/", |at| &path[..=at]);
        format!("{folder}{reference}")
    };
    Url::parse(&format!("{scheme}://{}{target}", base.authority())).map(tidy)
}

/// The path of a target, and the query with its `?`.
fn parts(target: &str) -> (&str, &str) {
    target.split_at(target.find('?').unwrap_or(target.len()))
}

/// Takes `.` and `..` out of the path (RFC 3986 section 5.2.4).
fn tidy(mut url: Url) -> Url {
    let (path, query) = parts(&url.target);
    let mut kept: Vec<&str> = Vec::new();
    let mut folder = false;
    for part in path.split('/').skip(1) {
        folder = part == "." || part == "..";
        if part == ".." {
            kept.pop();
        } else if part != "." {
            kept.push(part);
        }
    }
    let mut target = String::new();
    for part in &kept {
        target.push('/');
        target.push_str(part);
    }
    if folder || target.is_empty() {
        target.push('/');
    }
    target.push_str(query);
    url.target = target;
    url
}
