// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/files/src/date.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

//! HTTP dates, from `datetime::http`: `Last-Modified`, `Date` and the
//! conditional request fields.

pub use datetime::http::{format, parse};
