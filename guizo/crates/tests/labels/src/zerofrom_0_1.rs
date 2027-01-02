// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::borrow::Cow;
use zerofrom::ZeroFrom;

#[derive(ZeroFrom)]
struct Name<'a> {
    text: Cow<'a, str>,
    size: u32,
}

pub fn main() {
    let owned = Name {
        text: Cow::Owned("other".to_string()),
        size: 5,
    };
    let view = Name::zero_from(&owned);
    println!("{} {}", view.text, view.size);
}
