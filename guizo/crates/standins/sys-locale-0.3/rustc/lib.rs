// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `sys-locale` calls.

pub fn locales() -> Vec<String> {
    sys_locale::get_locales().collect()
}
