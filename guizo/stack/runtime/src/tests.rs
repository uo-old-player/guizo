// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Open Rattle contributors
//
// From Open Rattle, https://github.com/openrattleorg/rattle,
// stack/runtime/src/tests.rs, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.
// Modified by the Guizo project: this note was added, and it has the tests of `branches`, `fd`, `process`, `simulate`, `udp` and `unix`.

mod branches;
mod executor;
#[cfg(unix)]
mod fd;
mod future;
#[cfg(any(unix, windows))]
mod net;
// Rattle links `std::process` only in `build --unproved`, so under it guizo/programs.rs has these cases.
#[cfg(all(target_os = "linux", not(target_env = "")))]
mod process;
mod simulate;
mod time;
#[cfg(any(unix, windows))]
mod udp;
#[cfg(unix)]
mod unix;
