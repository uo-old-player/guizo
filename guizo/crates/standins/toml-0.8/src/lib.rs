// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `toml` 0.8. The values, the tables and `toml!` are the files of `toml` itself. `rustc` builds
//! `toml_edit`, which reads a text, and `toml`, which writes one, and this calls them.
//!
//! Not here: the types `ser::Serializer` and `ser::ValueSerializer`, and `ReadmeDoctests`. A value is made into data
//! as a whole before it is written, so an error of a `Serialize` of yours comes before one of `toml`.

pub mod map;
pub mod value;

pub mod de;
pub mod ser;

#[doc(hidden)]
pub mod macros;

mod table;

pub use crate::de::{from_str, Deserializer};
pub use crate::ser::{to_string, to_string_pretty};
#[doc(inline)]
pub use crate::value::Value;
pub use serde_spanned::Spanned;
pub use table::Table;
