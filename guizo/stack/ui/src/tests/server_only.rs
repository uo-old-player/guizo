// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), stack/ui/src/tests/server_only.rs, commit
// bb6e3cf11ffa11708186ffb9928490b528d508d2, under Apache-2.0.
// Modified by the Guizo project: this note was added, and nothing else changed.

use crate::{on_server, server_only};

server_only! {
    const WORD: &str = "server";

    fn word() -> &'static str {
        WORD
    }
}

#[test]
fn a_crates_own_tests_see_its_server_code() {
    assert_eq!(on_server!(word().len()), Some(6));
}
