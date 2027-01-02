// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, for the library `client` of Open Rattle
// (https://github.com/openrattleorg/rattle), which has no such file at commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2.

//! Where a redirect leads, and what goes there.

use crate::redirect::{join, next};
use crate::request::Request;
use crate::url::Url;
use crate::{Error, Response};

fn full(url: &Url) -> String {
    format!("{}://{}{}", if url.secure { "https" } else { "http" }, url.authority(), url.target)
}

/// The examples of RFC 3986 section 5.4 that a client of HTTP can meet. Its base has a parameter, `;p`.
#[test]
fn a_reference_is_read_from_its_base() {
    let base = Url::parse("http://a/b/c/d;p?q").unwrap();
    let cases = [
        ("g", "http://a/b/c/g"),
        ("./g", "http://a/b/c/g"),
        ("g/", "http://a/b/c/g/"),
        ("/g", "http://a/g"),
        ("//g", "http://g/"),
        ("?y", "http://a/b/c/d;p?y"),
        ("g?y", "http://a/b/c/g?y"),
        ("#s", "http://a/b/c/d;p?q"),
        ("g#s", "http://a/b/c/g"),
        ("g?y#s", "http://a/b/c/g?y"),
        (";x", "http://a/b/c/;x"),
        ("", "http://a/b/c/d;p?q"),
        (".", "http://a/b/c/"),
        ("./", "http://a/b/c/"),
        ("..", "http://a/b/"),
        ("../g", "http://a/b/g"),
        ("../..", "http://a/"),
        ("../../g", "http://a/g"),
        ("../../../g", "http://a/g"),
        ("/./g", "http://a/g"),
        ("/../g", "http://a/g"),
        ("g.", "http://a/b/c/g."),
        ("..g", "http://a/b/c/..g"),
        ("./g/.", "http://a/b/c/g/"),
        ("g/../h", "http://a/b/c/h"),
        ("g?y/../x", "http://a/b/c/g?y/../x"),
        ("/a?b=http://c/", "http://a/a?b=http://c/"),
        ("https://b:81/x/../y", "https://b:81/y"),
        ("HTTP://b", "http://b/"),
        ("/a//b", "http://a/a//b"),
    ];
    for (reference, want) in cases {
        assert_eq!(join(&base, reference).map(|url| full(&url)).unwrap_or_else(|e| format!("{e:?}")), want, "{reference:?}");
    }
    assert_eq!(full(&join(&Url::parse("https://[::1]:8443/a").unwrap(), "b").unwrap()), "https://[::1]:8443/b");
    for bad in ["ftp://b/", "javascript:x", "g:h", "//", "http:g", "/a b", "/a\r\nb", "//user@b/"] {
        assert!(matches!(join(&base, bad), Err(Error::BadUrl(_))), "{bad:?}");
    }
}

fn led(method: &str, status: u16, location: Option<&str>) -> Result<Option<Request>, Error> {
    let mut request = Request::new(method, "https://a.example/x").unwrap().body(b"hello");
    for (name, value) in [("Authorization", "s"), ("cookie", "c=1"), ("Content-Type", "text/plain"), ("X-Own", "1")] {
        request = request.header(name, value).unwrap();
    }
    let headers = location.map(|to| ("Location".to_string(), to.to_string())).into_iter().collect();
    next(&request, &Response { status, headers, body: Vec::new() })
}

#[test]
fn the_status_says_what_becomes_of_the_method_and_the_body() {
    let cases = [
        ("GET", 301, "GET", true),
        ("POST", 301, "GET", false),
        ("POST", 302, "GET", false),
        ("PUT", 302, "PUT", true),
        ("PUT", 303, "GET", false),
        ("HEAD", 303, "HEAD", true),
        ("POST", 307, "POST", true),
        ("POST", 308, "POST", true),
    ];
    for (method, status, want, body) in cases {
        let request = led(method, status, Some("/y")).unwrap().unwrap();
        assert_eq!((request.method(), request.has_body()), (want, body), "{method} {status}");
        assert_eq!(request.url().target, "/y");
        let names: Vec<&str> = request.fields().iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(names.contains(&"Content-Type"), body, "{method} {status}");
        assert!(names.contains(&"X-Own") && names.contains(&"cookie"));
    }
    for (status, location) in [(200, Some("/y")), (300, Some("/y")), (304, Some("/y")), (305, Some("/y")), (302, None)] {
        assert_eq!(led("GET", status, location), Ok(None), "{status}");
    }
}

#[test]
fn a_secret_stays_with_its_scheme_host_and_port() {
    let secret = |to: &str| led("GET", 307, Some(to)).unwrap().unwrap().fields().iter().any(|(name, _)| name == "Authorization" || name == "cookie");
    for same in ["/y", "https://A.example/", "https://a.example:443/"] {
        assert!(secret(same), "{same}");
    }
    for other in ["https://b.example/", "https://a.example:444/", "//x.a.example/", "https://a.example./"] {
        assert!(!secret(other), "{other}");
    }
    assert_eq!(led("GET", 307, Some("http://a.example/")), Err(Error::BadUrl("a redirect from https:// to http://")));
}
