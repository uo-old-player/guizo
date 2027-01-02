// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/middleware/src/headers.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

//! Changing a response's headers. `Response` can only add a header, so
//! removing one means replacing them all (`Response::with_headers`), with its
//! status, body or pieces, framing (chunks, a promised length, `until_close`)
//! and the takeover of a `101` (what serves the connection after it,
//! `Response::switching`) kept.

use http::response::Response;

/// `response` with its headers replaced by `edit(headers)`.
pub fn rebuild(response: Response, edit: impl FnOnce(Vec<(String, String)>) -> Vec<(String, String)>) -> Response {
    let headers = edit(response.headers().to_vec());
    response.with_headers(headers).unwrap_or_else(|_| failed())
}

/// `response` with one more header, or a 500 when the field is refused. A
/// program built with Rattle aborts on a panic, so a layer never panics.
pub fn with_field(response: Response, name: &str, value: &str) -> Response {
    response.header(name, value).unwrap_or_else(|_| failed())
}

fn failed() -> Response {
    Response::text(500, "internal server error")
}

/// Says the answer depends on request header `name` (RFC 9110 section 12.5.5),
/// unless a `Vary` already names it, or is `*`.
pub fn vary(response: Response, name: &str) -> Response {
    let listed = response
        .headers()
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case("vary"))
        .any(|(_, v)| v.split(',').map(str::trim).any(|item| item == "*" || item.eq_ignore_ascii_case(name)));
    if listed { response } else { with_field(response, "Vary", name) }
}

/// The values of every header called `name`, ignoring case, each split at commas
/// (a list field may be sent as one line or as many, RFC 9110 section 5.3).
pub fn list<'a>(headers: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    headers
        .iter()
        .filter(|(n, _)| n.eq_ignore_ascii_case(name))
        .flat_map(|(_, v)| v.split(','))
        .map(|item| item.trim_matches(|c| c == ' ' || c == '\t'))
        .filter(|item| !item.is_empty())
        .collect()
}
