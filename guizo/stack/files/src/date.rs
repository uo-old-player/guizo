// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/files/src/date.rs, commit
// a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

//! HTTP dates, from `datetime::http`: `Last-Modified`, `Date` and the
//! conditional request fields.

pub use datetime::http::{format, parse};
