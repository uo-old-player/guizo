// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Guizo project: the tests of corrections 45 and 110 of guizo/registry/corrections.toml, by ilia-ershov and
// Aditya Pratap Singh, in a file of their own.

//! Where a line ends for an editor, and the address of a definition.

use super::{LineIndex, URI, json, session};

#[test]
fn positions_exclude_the_line_ending() {
    let line = "λ𝕀"; // three UTF-16 units
    for ending in ["\n", "\r\n", "\r"] {
        let text = format!("{line}{ending}");
        let idx = LineIndex::new(&text);
        assert_eq!(idx.offset(0, 99), line.len(), "{ending:?}");
        for byte in line.len()..text.len() {
            assert_eq!(idx.position(byte), (0, 3), "{ending:?}");
        }
        assert_eq!(idx.position(text.len()), (1, 0), "{ending:?}");
        assert_eq!(idx.offset(1, 0), text.len(), "{ending:?}");
    }
}

#[test]
fn a_diagnostic_on_the_cr_of_crlf_covers_the_line_break() {
    let idx = LineIndex::new("x\r\ny");
    assert_eq!(
        idx.range_json(1, 2),
        json!({"start": {"line": 0, "character": 1}, "end": {"line": 1, "character": 0}})
    );
    // An empty range between CR and LF stays empty.
    assert_eq!(idx.range_json(2, 2), idx.range_json(1, 1));
}

/// A project file's `"../../lib"` leaves its `..` in the paths of that library's files. An editor knows a
/// document by the text of its URI, so the URI of a definition there has to be the one without them.
#[test]
fn a_definitions_uri_has_no_dot_segments() {
    let (out, _) = session(&[
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}}),
        json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
            "textDocument": {"uri": URI, "languageId": "antt", "version": 1, "text": "dotted\n"}}}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "textDocument/definition",
               "params": {"textDocument": {"uri": URI}, "position": {"line": 0, "character": 1}}}),
    ]);
    let answer = out.iter().find(|m| m["id"] == 2).unwrap();
    assert_eq!(answer["result"][0]["uri"], "file:///no/such/folder/Far.rt");
}
