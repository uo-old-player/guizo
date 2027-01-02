// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Asks an address of the web for its page, and prints what comes back.
//!
//! For `https://`, the server has to show a certificate for that name, under one of the roots of a file in PEM.
//! It ends with 1, and says why, when it has no answer, and when the status of the answer is not 200.

use client::{Options, Roots, request::Request, send};
use std::io::Write;
use std::sync::Arc;

/// Where Debian, Ubuntu and others keep the roots that they trust.
const ROOTS: &str = "/etc/ssl/certs/ca-certificates.crt";

fn roots(file: &str) -> Result<Roots, String> {
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let mut roots = Roots::new();
    for one in tls::pem::certificates(&text).map_err(|error| format!("{file}: {error}"))? {
        // A root that this library can't read is not trusted.
        let _ = roots.add_der(&one);
    }
    if roots.is_empty() { Err(format!("{file}: no root in it can be used")) } else { Ok(roots) }
}

fn page(url: &str, file: &str) -> Result<Vec<u8>, String> {
    let options = Options { tls: Some(Arc::new(roots(file)?)), ..Options::default() };
    let request = Request::new("GET", url).map_err(|error| format!("{error:?}"))?;
    let answer = send(&request, &options).map_err(|error| format!("{error:?}"))?;
    if answer.status == 200 { Ok(answer.body) } else { Err(format!("the status is {}", answer.status)) }
}

fn main() {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let Some(url) = words.first() else {
        eprintln!("usage: get_page URL [ROOTS.pem]");
        std::process::exit(2);
    };
    let file = words.get(1).map_or(ROOTS, String::as_str);
    let done = page(url, file).and_then(|body| std::io::stdout().write_all(&body).map_err(|error| error.to_string()));
    if let Err(why) = done {
        eprintln!("get_page: {why}");
        std::process::exit(1);
    }
}
