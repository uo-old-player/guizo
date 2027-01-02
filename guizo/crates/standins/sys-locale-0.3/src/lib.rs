// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `sys-locale` 0.3. `rustc` builds the real crate, and this calls it.

pub fn get_locale() -> Option<String> {
    get_locales().next()
}

pub fn get_locales() -> impl Iterator<Item = String> {
    sys_locale_rustc::locales().into_iter()
}
