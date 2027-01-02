// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// A crate with no `main` starts from what another crate can name. So only the first of these is refused.

pub mod shown {
    pub fn start() {
        super::from_a_public_module(1u8);
    }
}

mod hidden {
    #[allow(dead_code)]
    pub fn start() {
        super::from_a_private_module(1u8);
    }
}

fn from_a_public_module<T>(value: T) {
    from_a_public_module(Some(value));
}

#[allow(dead_code)]
fn from_a_private_module<T>(value: T) {
    from_a_private_module(Some(value));
}

pub fn only_generic<T>(value: T) {
    only_generic(Some(value));
}
