// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! What a crate of macros calls `proc_macro`. In rustc that is the compiler itself. Here a macro runs in
//! an ordinary program, before the compiler, on the tokens of proc-macro2.
pub use proc_macro2::token_stream;
pub use proc_macro2::{Delimiter, Group, Ident, LexError, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Whether the compiler is there to answer. It is not.
pub fn is_available() -> bool {
    false
}
