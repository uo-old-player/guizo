// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `client` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! What a request and an answer are in the fields of HTTP/2, and what of an answer is refused.

use crate::h2::{fields_of, Answer, Session};
use crate::request::Request;
use crate::{Error, Http, Options, Response};
use http2::hpack::Header;
use std::net::TcpListener;

fn field(name: &str, value: &str) -> Header {
    Header::new(name.as_bytes(), value.as_bytes())
}

/// An answer to `method` with these fields and this body, which comes in two parts.
fn answer(method: &str, fields: &[(&str, &str)], body: &[u8], options: &Options) -> Result<Response, Error> {
    let mut answer = Answer { bodiless: method == "HEAD", ..Answer::default() };
    answer.start(fields.iter().map(|(name, value)| field(name, value)).collect(), options)?;
    let (first, second) = body.split_at(body.len() / 2);
    answer.more(first, options)?;
    answer.more(second, options)?;
    answer.whole()
}

#[test]
fn a_request_says_its_place_in_four_fields_and_its_names_in_small_letters() {
    let request = Request::new("POST", "https://Example.com:8443/a?b=c").unwrap();
    let mut request = request.body(b"hello");
    for (name, value) in [("X-One", " 1\t"), ("TE", "gzip"), ("te", "trailers"), ("Upgrade", "h2c"), ("Authorization", "b")] {
        request = request.header(name, value).unwrap();
    }
    let want = [
        field(":method", "POST"),
        field(":scheme", "https"),
        field(":authority", "Example.com:8443"),
        field(":path", "/a?b=c"),
        field("x-one", "1"),
        field("te", "trailers"),
        Header::sensitive(b"authorization", b"b"),
        field("content-length", "5"),
    ];
    assert_eq!(fields_of(&request), want);
    let plain = fields_of(&Request::new("GET", "http://h/").unwrap());
    assert_eq!(plain, [field(":method", "GET"), field(":scheme", "http"), field(":authority", "h"), field(":path", "/")]);
}

#[test]
fn an_answer_that_is_not_well_formed_is_refused() {
    let options = Options::default();
    let good = answer("GET", &[(":status", "200"), ("content-length", "4"), ("x-a", "b c")], b"body", &options).unwrap();
    assert_eq!((good.status, good.header("X-A"), good.body.as_slice()), (200, Some("b c"), &b"body"[..]));

    let bad: [&[(&str, &str)]; 16] = [
        &[],
        &[("x-a", "b")],
        &[("x-a", "b"), (":status", "200")],
        &[(":status", "200"), (":status", "200")],
        &[(":status", "200"), (":path", "/")],
        &[(":status", "20")],
        &[(":status", "+20")],
        &[(":status", "099")],
        &[(":status", "200"), ("X-A", "b")],
        &[(":status", "200"), ("", "b")],
        &[(":status", "200"), ("connection", "close")],
        &[(":status", "200"), ("transfer-encoding", "chunked")],
        &[(":status", "200"), ("x-a", "b\r\nx-c: d")],
        &[(":status", "200"), ("x-a", " b")],
        &[(":status", "200"), ("content-length", "+4")],
        &[(":status", "200"), ("content-length", "4"), ("content-length", "5")],
    ];
    for fields in bad {
        assert!(matches!(answer("GET", fields, b"body", &options), Err(Error::Malformed(_))), "{fields:?}");
    }
}

#[test]
fn a_body_has_the_length_that_was_said_and_no_more_than_the_limit() {
    let options = Options::default();
    let said = |length: &str, method: &str, body: &[u8]| answer(method, &[(":status", "200"), ("content-length", length)], body, &options);
    assert!(said("5", "GET", b"body").unwrap_err().is_cut_off());
    let more = said("3", "GET", b"body").unwrap_err();
    assert!(matches!(more, Error::Malformed(_)) && !more.is_cut_off());
    assert_eq!(said("1000", "HEAD", b"").unwrap().body, b"");
    assert!(matches!(said("4", "HEAD", b"body"), Err(Error::Malformed(_))));
    assert!(matches!(answer("GET", &[(":status", "204")], b"body", &options), Err(Error::Malformed(_))));

    let small = Options { max_body: 3, ..Options::default() };
    let status = (":status", "200");
    assert_eq!(answer("GET", &[status], b"abc", &small).unwrap().body, b"abc");
    assert_eq!(answer("GET", &[status], b"abcd", &small), Err(Error::TooLarge("the body")));
    assert_eq!(answer("GET", &[status, ("content-length", "4")], b"", &small), Err(Error::TooLarge("the body")));
    assert_eq!(answer("HEAD", &[status, ("content-length", "4")], b"", &small).unwrap().status, 200);
    let few = Options { max_headers: 1, ..Options::default() };
    assert!(answer("GET", &[status, ("a", "b")], b"", &few).is_ok());
    assert_eq!(answer("GET", &[status, ("a", "b"), ("c", "d")], b"", &few), Err(Error::TooLarge("the fields")));
    let short = Options { max_head: 20, ..Options::default() };
    assert_eq!(answer("GET", &[status, ("a", "0123456789")], b"", &short), Err(Error::TooLarge("the head")));
}

#[test]
fn a_session_is_for_one_server() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let options = Options { http: Http::Two, ..Options::default() };
    let mut session = Session::connect(&format!("http://127.0.0.1:{port}/"), &options).unwrap();
    for other in [format!("http://localhost:{port}/"), format!("https://127.0.0.1:{port}/"), "http://127.0.0.1:1/".to_string()] {
        let request = Request::new("GET", &other).unwrap();
        assert_eq!(session.send(&request, &options), Err(Error::BadRequest("the session is with another server")), "{other}");
    }
    assert!(session.is_open());
    // A server that says nothing holds the caller no longer than the timeout, and the session is over then.
    let request = Request::new("GET", &format!("http://127.0.0.1:{port}/")).unwrap();
    let quick = Options { timeout: std::time::Duration::from_millis(200), ..options.clone() };
    assert_eq!(session.send(&request, &quick), Err(Error::Timeout));
    assert!(!session.is_open());
    assert!(matches!(session.send(&request, &options), Err(Error::Malformed(_))));
}
