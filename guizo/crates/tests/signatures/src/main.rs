// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `minisign-verify`: the public test vectors of the crate, and what is refused.

use std::error::Error as _;

use minisign_verify::{Error, PublicKey, Signature};

const KEY: &str = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";

const LEGACY: &str = "untrusted comment: signature from minisign secret key
RWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaVWuNrm73YiIiJbq71Wi+dP9eKL8OC351vwIasSSbXxwA=
trusted comment: timestamp:1555779966\tfile:test
QtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==";

const HASHED: &str = "untrusted comment: signature from minisign secret key
RUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=
trusted comment: timestamp:1556193335\tfile:test
y/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==";

fn said(what: &str, result: Result<(), Error>) {
    match result {
        Ok(()) => println!("{what}: ok"),
        Err(why) => println!("{what}: {why} / {why:?} / {}", why.source().is_some()),
    }
}

fn main() -> Result<(), Error> {
    let key = PublicKey::from_base64(KEY)?;
    let legacy = Signature::decode(LEGACY)?;
    let hashed = Signature::decode(HASHED)?;
    println!("{:?} {}", key.untrusted_comment(), hashed.trusted_comment());
    println!("{}", legacy.untrusted_comment());
    said("hashed", key.verify(b"test", &hashed, false));
    said("legacy", key.verify(b"test", &legacy, true));
    said("legacy refused", key.verify(b"test", &legacy, false));
    said("other data", key.verify(b"Test", &hashed, false));
    said("short key", PublicKey::from_base64("RWQf").map(drop));
    said("not base64", PublicKey::from_base64("!!!!").map(drop));
    said("one line", Signature::decode("untrusted comment: x").map(drop));
    said("no file", Signature::from_file("/nonexistent/guizo.sig").map(drop));

    let file = format!("untrusted comment: minisign public key\n{KEY}");
    let read = PublicKey::decode(&file)?;
    println!("{:?} {}", read.untrusted_comment(), read == key);
    println!("{read:?}");

    let mut stream = key.verify_stream(&hashed)?;
    stream.update(b"te");
    stream.update(b"st");
    said("stream", stream.finalize());
    said("stream legacy", key.verify_stream(&legacy).map(drop));
    let long: Vec<u8> = (0..100_000u32).map(|n| (n % 251) as u8).collect();
    said("long", key.verify(&long, &hashed, false));
    Ok(())
}
