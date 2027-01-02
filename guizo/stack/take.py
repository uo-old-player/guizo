# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

"""Takes the libraries of crates.txt from a checkout of Open Rattle, or compares them with it.

Each source gets a note that says where it came from. Any other file is data of a test, and
stays as it is. Nothing else is changed here, so `--check` can take the note away and compare every file
with the origin, byte for byte. A change to a file is in EDITS, which this script makes, and the note of the
file says it.

A pull request may go ahead of the origin. ahead.txt names the files that one changed or brought, and `--ahead` writes
such lines, and what the notes of the files say of it. Those files are left out of what is written and compared.

Usage: python3 guizo/stack/take.py CHECKOUT_OF_OPEN_RATTLE [--commit COMMIT] [--check]
       python3 guizo/stack/take.py --commits
       python3 guizo/stack/take.py --ahead NUMBER LOGIN FILE...
"""

from __future__ import annotations

import argparse
import io
import subprocess
import sys
import tarfile
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "tools"))
from guizo_tools import scan  # noqa: E402

DOMAINS = tomllib.loads((HERE.parent / "registry/policy.toml").read_text(encoding="utf-8"))["allowed_email_domains"]
# The files that get a note. The proved text of http's reader is an .rt file.
SOURCES = (".rs", ".rt")
COMMIT = "bb6e3cf11ffa11708186ffb9928490b528d508d2"
# The libraries that are from another commit than that. Every file of json that changed since is one that is ahead.
LATER = {
    "docs": "4f36dbef49b2921158e45ac58736b33c6f5cbd3e",
    "json": "a0582d826dd6f805ca2345c12ac156852eceab3c",
    "lsp": "4f36dbef49b2921158e45ac58736b33c6f5cbd3e",
}
# Files that stay in the origin. They are for JPEG: they follow the code of libjpeg and name no licence of it, so a person
# has to look first.
LEFT_OUT = frozenset({"image/src/jpeg.rs",
                      *(f"image/src/jpeg/{it}.rs" for it in ("color", "dct", "decode", "encode", "entropy", "meta", "tests"))})
# Libraries whose sources are `.rt` files of the dialect of Rust in the origin. Here each is an `.rs` file without
# the line that names the dialect, since `rustc` builds the same sources.
DIALECT = frozenset({"docs", "lsp"})
DIALECT_LINE = b"#![dialect(Rust)]\n\n"
# Libraries of crates.txt that are not from Open Rattle. guizo/stack/README.md says where each is from.
OWN = frozenset({
    "allocations", "breaks", "mcp", "mmap", "model", "normalization", "number", "regex-lite", "restart", "retry",
    "terminal", "ui-window", "watch", "world", "xml", "zip",
})
# Before a test that needs a panic to be caught, or the words that the test program of `rustc` knows.
ONLY_RUSTC = '#[cfg(panic = "unwind")]\n'
# FILE: what the note says of the change, and the pairs of the text of the origin, which stands there once, and ours.
# Two texts in the place of the first are where a part begins and what stands behind it.
# In place of a new text: what stands there, with the pictures as PNG.
AS_PNG = "\0as png"
EDITS: dict[str, tuple[str, list[tuple[str | tuple[str, str], str]]]] = {
    "docs/src/run.rs": (
        "this note was added, and a crate whose root is `lib.rs` or `main.rs` is read too, as before",
        [
            ('Some("lib.rt" | "main.rt" | "mod.rs")', 'Some("lib.rt" | "main.rt" | "lib.rs" | "main.rs" | "mod.rs")'),
            ('let root = [src.join("lib.rt"), src.join("main.rt")]',
             'let root = [src.join("lib.rt"), src.join("main.rt"), src.join("lib.rs"), src.join("main.rs")]'),
        ],
    ),
    "toml/src/tests.rs": (
        "this note was added, and a comment after each address of the example, for leak-scan",
        [
            ('  ip = "10.0.0.1"\n', '  ip = "10.0.0.1" # leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('  ip = "10.0.0.2"\n', '  ip = "10.0.0.2" # leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('Some("10.0.0.1"));\n', 'Some("10.0.0.1")); // leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
        ],
    ),
    "image/src/lib.rs": (
        "this note was added, and JPEG left out, so a file of that format is `Unsupported`",
        [
            ("//! `image`: PNG and JPEG read and written, and pictures made smaller, in\n", "//! `image`: PNG read and written, and pictures made smaller, in\n"),
            ("//! PNG (`png`) and JPEG (`jpeg`), resampling (`resize`), and turning colours\n", "//! PNG (`png`), resampling (`resize`), and turning colours\n"),
            ("other formats (AVIF, WebP, GIF)", "other formats (JPEG, AVIF, WebP, GIF)"),
            ("//! The properties it keeps, tested in `tests.rs`, `png/tests.rs`,\n//! `jpeg/tests.rs` and `icc/tests.rs`:\n"
             "//! - a picture reads as other decoders read it, exactly: a JPEG as\n//!   libjpeg-turbo, a PNG as Pillow and ImageMagick, checked against fixed\n"
             "//!   files written by other encoders and, in `test.py`, against Pillow on\n//!   random files;\n"
             "//! - what `png::encode` writes reads back as the same pixels, and what\n//!   `jpeg::encode` writes reads back close to them;\n",
             "//! The properties it keeps, tested in `tests.rs`, `png/tests.rs`\n//! and `icc/tests.rs`:\n"
             "//! - a picture reads as Pillow and ImageMagick read it, exactly, checked\n//!   against fixed files written by other encoders;\n"
             "//! - what `png::encode` writes reads back as the same pixels;\n"),
            ("one that uses a part of the format that is not read here (a CMYK JPEG,\n//!   a PNG with a gamma other than sRGB's) is `Unsupported`",
             "one that uses a part of the format that is not read here (a PNG with\n//!   a gamma other than sRGB's), or is a JPEG, is `Unsupported`"),
            ("pub mod jpeg;\n", ""),
            ("/// The formats read and written here.\n", "/// The formats that are known by their first bytes. Only PNG is read and written here.\n"),
            ("/// The picture in `bytes`, PNG or JPEG by its first bytes.\n", "/// The picture in `bytes`, if they are a PNG by the first of them.\n"),
            ("jpeg::decode(bytes).map(|image| (Format::Jpeg, image))", "Err(Error::Unsupported(\"a JPEG\"))"),
        ],
    ),
    "image/src/tests.rs": (
        "this note was added, and the test of what a file is by its first bytes asks that a JPEG is refused",
        [
            ("use crate::{Error, Format, Image, MAX_PIXELS, decode, jpeg, png, resize};\n", "use crate::{Error, Format, Image, MAX_PIXELS, decode, png, resize};\n"),
            ("    let as_jpeg = jpeg::encode(&image, 90).unwrap();\n", "    let as_jpeg = [0xFF, 0xD8, 0xFF, 0xE0];\n"),
            ("    assert!(matches!(decode(&as_jpeg), Ok((Format::Jpeg, read)) if read.width() == 3 && read.height() == 2));\n",
             "    assert!(matches!(decode(&as_jpeg), Err(Error::Unsupported(_))));\n"),
        ],
    ),
    "orm/src/tests.rs": (
        "this note was added, and the test that catches a panic left to `rustc`",
        [("#[test]\nfn a_panic_in_a_transaction_rolls_it_back", ONLY_RUSTC + "#[test]\nfn a_panic_in_a_transaction_rolls_it_back")],
    ),
    "orm/src/tests/suite.rs": (
        "this note was added, and the two tests that catch a panic or start themselves again left to `rustc`",
        [
            ("#[test]\nfn a_panic_in_a_transaction_of_the_embedded", ONLY_RUSTC + "#[test]\nfn a_panic_in_a_transaction_of_the_embedded"),
            ("#[test]\nfn a_program_that_dies", ONLY_RUSTC + "#[test]\nfn a_program_that_dies"),
        ],
    ),
    "client/src/pool.rs": (
        "this note was added, and the test that catches a panic left to `rustc`",
        [("    #[test]\n    fn a_poisoned_idle_lock_is_recovered(", f"    {ONLY_RUSTC}    #[test]\n    fn a_poisoned_idle_lock_is_recovered(")],
    ),
    "client/src/tests.rs": (
        "this note was added, the tests that start `openssl` are built with Guizo too, and comments after three addresses for leak-scan",
        [
            ("// The live tests start `openssl`, and Rattle's std has no `process::Child`: they are built where a panic unwinds.\n"
             "// Their server listens on a Unix socket.\n"
             "#[cfg(all(unix, panic = \"unwind\"))]\nmod tls;\n#[cfg(all(unix, panic = \"unwind\"))]\nmod client_auth;\n",
             "// The live tests start `openssl`. Their server listens on a Unix socket.\n"
             "#[cfg(unix)]\nmod tls;\n#[cfg(unix)]\nmod client_auth;\n"),
            ('"http://192.168.0.1/", "http://0.0.0.0/", "http://[::]/", "http://[::ffff:192.0.2.1]/"] {\n',  # leakscan:allow private-ipv4
             '"http://192.168.0.1/", "http://0.0.0.0/", "http://[::]/", "http://[::ffff:192.0.2.1]/"] { // leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('        "http://example.com@evil.test/",\n',  # leakscan:allow email
             '        "http://example.com@evil.test/", // leakscan:allow email\n'),  # leakscan:allow email
            ('"http://example.com@evil.test/"] {\n',  # leakscan:allow email
             '"http://example.com@evil.test/"] { // leakscan:allow email\n'),  # leakscan:allow email
        ],
    ),
    "client/src/tests/client_auth.rs": (
        "this note was added, and a comment after an address for leak-scan",
        [('"email:ann@corp.example", when, issuer)\n', '"email:ann@corp.example", when, issuer) // leakscan:allow email\n')],  # leakscan:allow email
    ),
    "x509/src/tests/client.rs": (
        "this note was added, and a comment after an address for leak-scan",
        [('email("ann@corp.example")]), key_usage_digital_signature(), eku(&[oid::CLIENT_AUTH])]\n}',  # leakscan:allow email
          'email("ann@corp.example")]), key_usage_digital_signature(), eku(&[oid::CLIENT_AUTH])] // leakscan:allow email\n}')],  # leakscan:allow email
    ),
    "x509/src/tests/name.rs": (
        "this note was added, and a comment after an address for leak-scan",
        [('b"a@b.c"))).is_ok());\n', 'b"a@b.c"))).is_ok()); // leakscan:allow email\n')],  # leakscan:allow email
    ),
    "lsp/src/check.rs": (
        "this note was added, a shell gives the check its output file, which the library of Guizo cannot do yet, and what the check started is stopped with it",
        [
            ("//! Runs the check command beside the server, once the typing pauses.\n",
             "//! Runs the check command beside the server, once the typing pauses.\n"
             "//!\n"
             "//! What it prints goes into a file. A shell opens that one and then becomes the\n"
             "//! command, in a session of its own. `guizo check` is a script that starts the\n"
             "//! compiler, so to stop it is to stop all that it started.\n"),
            ("use std::fs::{self, File};\n", "use std::fs::File;\n"),
            ("/// How long nothing has to change", "/// Opens the file of the report, and becomes the command that stands behind it.\n"
             "const INTO_REPORT: &str = \"exec >\\\"$1\\\" 2>&1; shift; exec setsid \\\"$@\\\"\";\n\n"
             "/// How a shell ends that could not run the command, or did not find it.\nconst NOT_RUN: [i32; 2] = [126, 127];\n\n"
             "/// How long nothing has to change"),
            ("        // Neither does anything to one that has ended and was waited for.\n",
             "        // One that has ended was waited for, and its number may be that of another by now.\n"
             "        if let Ok(None) = self.0.try_wait() {\n"
             "            let _ = Command::new(\"/bin/sh\")\n"
             "                .args([\"-c\", \"kill -s KILL -- \\\"-$1\\\"\", \"stop\"])\n"
             "                .arg(self.0.id().to_string())\n"
             "                .stderr(Stdio::null())\n"
             "                .status();\n"
             "        }\n"
             "        // Neither does anything to one that has ended and was waited for.\n"),
            ("        let passed = status?.is_some_and(|s| s.success());\n",
             "        let report = String::from_utf8_lossy(&report).into_owned();\n"
             "        let status = status?;\n"
             "        if status.and_then(|s| s.code()).is_some_and(|code| NOT_RUN.contains(&code)) {\n"
             "            return Err(io::Error::other(report));\n"
             "        }\n"
             "        let passed = status.is_some_and(|s| s.success());\n"),
            ("Ok(Some(Ended { report: String::from_utf8_lossy(&report).into_owned(), passed, shadow }))\n",
             "Ok(Some(Ended { report, passed, shadow }))\n"),
            ("    let report = fs::File::create(shadow.file(\"report\"))?;\n    let child = Command::new(program)\n",
             "    let child = Command::new(\"/bin/sh\")\n        .args([\"-c\", INTO_REPORT, \"check\"])\n"
             "        .arg(shadow.file(\"report\"))\n        .arg(program)\n"),
            ("        .stdin(Stdio::null())\n        .stdout(report.try_clone()?)\n        .stderr(report)\n", "        .stdin(Stdio::null())\n"),
        ],
    ),
    "lsp/src/shadow.rs": (
        "this note was added, and the copy has the name of the workspace and a path that comes again, since `guizo check` takes the name of a crate from its folder and keeps what held by its path",
        [
            ("use std::collections::HashMap;\nuse std::io::{self, Write};\n", "use std::collections::HashMap;\nuse std::ffi::{OsStr, OsString};\nuse std::io::{self, Write};\n"),
            ("use std::sync::atomic::{AtomicU32, Ordering};\nuse std::time::{SystemTime, UNIX_EPOCH};\nuse std::{env, fs, process};\n", "use std::{env, fs};\n"),
            ("pub struct Shadow {\n    folder: PathBuf,\n}\n",
             "pub struct Shadow {\n    folder: PathBuf,\n    /// The name of the workspace's folder.\n    name: OsString,\n}\n\n"
             "/// How many copies there can be at once, with those that a killed server left.\nconst MOST: u32 = 1000;\n"),
            (("        let time = SystemTime::now()", "        // From here on, a failure drops it"),
             "        // The first name that is free, so that the next copy is where this one was.\n"
             "        // `create` refuses a folder that exists, so nobody else can have made it.\n"
             "        let mut number = 0;\n"
             "        let folder = loop {\n"
             "            let folder = env::temp_dir().join(format!(\"rattle-lsp-{number}\"));\n"
             "            match create(&folder) {\n"
             "                Ok(()) => break folder,\n"
             "                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && number < MOST => number += 1,\n"
             "                Err(e) => return Err(e),\n"
             "            }\n"
             "        };\n"),
            ("        let shadow = Shadow { folder: folder.canonicalize()? };\n",
             "        let name = root.file_name().unwrap_or(OsStr::new(\"workspace\")).to_owned();\n"
             "        let shadow = Shadow { folder: folder.canonicalize()?, name };\n"
             "        create(&shadow.file(\"workspace\"))?;\n"),
            ("        self.folder.join(\"workspace\")\n", "        self.file(\"workspace\").join(&self.name)\n"),
        ],
    ),
    "lsp/src/tests.rs": (
        "this note was added, one text is given to `fs::write` as a `&str`, since ours takes no `&&str`, and two tests were added, of the copy and of a check that is stopped",
        [("/// An editor that speaks to a server.\n",
          "// The Guizo project added these two.\n\n#[test]\nfn the_copy_has_the_name_of_the_workspace_and_a_path_that_comes_again() {\n"
          "    let folder = Folder::new(&[(\"my crate/src/lib.rt\", \"\")]);\n"
          "    let root = folder.0.join(\"my crate\");\n"
          "    let copy = || Shadow::new(&root, &HashMap::new()).unwrap();\n"
          "    let (one, other) = (copy(), copy());\n"
          "    assert_ne!(one.root(), other.root());\n"
          "    for shadow in [&one, &other] {\n"
          "        assert_eq!(shadow.root().file_name(), Some(std::ffi::OsStr::new(\"my crate\")));\n"
          "        assert!(shadow.root().join(\"src/lib.rt\").exists());\n"
          "    }\n"
          "    // One after the other has the same path. Other tests make copies too, so not always at once.\n"
          "    let comes_again = |_| {\n"
          "        let first = copy().root();\n"
          "        copy().root() == first || { std::thread::sleep(Duration::from_millis(5)); false }\n"
          "    };\n"
          "    assert!((0..1000).any(comes_again));\n"
          "}\n\n"
          "#[test]\nfn what_a_check_started_is_stopped_with_it() {\n"
          "    let folder = Folder::new(&[]);\n"
          "    let file = folder.0.join(\"number\");\n"
          "    let script = format!(\"sleep 60 & echo $! > '{}'; wait\", file.display());\n"
          "    let mut editor = Editor::new(&[\"sh\", \"-c\", &script], &[(\"src/lib.rt\", \"\")]);\n"
          "    editor.open(\"src/lib.rt\", \"a\");\n"
          "    editor.start();\n"
          "    let comes = |what: &dyn Fn() -> bool| (0..1000).any(|_| what() || { std::thread::sleep(Duration::from_millis(10)); false });\n"
          "    assert!(comes(&|| fs::read_to_string(&file).is_ok_and(|text| text.ends_with('\\n'))));\n"
          "    let started = Path::new(\"/proc\").join(fs::read_to_string(&file).unwrap().trim());\n"
          "    assert!(started.exists());\n"
          "    editor.change(\"src/lib.rt\", \"b\");\n"
          "    assert!(comes(&|| !started.exists()));\n"
          "}\n\n/// An editor that speaks to a server.\n"),
         ("            fs::write(path, text).unwrap();\n        }\n        folder\n", "            fs::write(path, *text).unwrap();\n        }\n        folder\n"),
         ('include_str!("source.rt")', 'include_str!("source.rs")')],
    ),
    "crypto/src/lib.rs": (
        "this note was added, and the first comment says that nothing is proved here",
        [
            (("//! Only SHA-256, SHA-384, SHA-512, HMAC-SHA-256, HKDF-SHA-256,\n", "//! nothing checks by machine that the running time"),
             "//! **Nothing here is proved, and it is EXPERIMENTAL.** The origin has proofs of\n"
             "//! SHA-256, SHA-384, SHA-512, HMAC-SHA-256, HKDF-SHA-256, PBKDF2-HMAC-SHA-256,\n"
             "//! ChaCha20, Poly1305 and the AEAD built from them. They were not taken, and nobody\n"
             "//! checked them here. Keys are not wiped from memory. It has had no outside review, and\n"),
        ],
    ),
    "https/src/tests.rs": (
        "this note was added, and two tests take what OpenSSL 3.0 prints too",
        [
            ('assert!(out.contains("0 s:CN=localhost") && out.contains("1 s:CN=Test CA"), "{out}");\n',
             'let out = out.replace(" = ", "="); // OpenSSL 3.0 has spaces there, and later ones have none.\n'
             '    assert!(out.contains("0 s:CN=localhost") && out.contains("1 s:CN=Test CA"), "{out}");\n'),
            ('assert!(out.to_lowercase().contains("no application protocol"), "{out}");\n',
             '// OpenSSL 3.0 has no name for this alert, only its number.\n'
             '    assert!(out.to_lowercase().contains("no application protocol") || out.contains("alert number 120"), "{out}");\n'),
        ],
    ),
    "https/src/tests/h3.rs": (
        "this note was added, and what needs a panic to be caught is asked with `rustc` only",
        [('[("/first", 500), ("/panic", 500), ("/odd", 500), ("/early", 501), ("/hi", 200)] {\n        assert_eq!(it.get(path).0, status, "{path}");\n    }\n',
          '[("/first", 500), ("/odd", 500), ("/early", 501), ("/hi", 200)] {\n        assert_eq!(it.get(path).0, status, "{path}");\n    }\n'
          '    ' + ONLY_RUSTC + '    assert_eq!(it.get("/panic").0, 500);\n')],
    ),
    "tls/src/lib.rs": (
        "this note was added, and the tests that start `openssl` are built with Guizo too",
        [
            ("// The live tests start `openssl`, and Rattle's std has no `process::Child`. Rattle aborts on a panic, so\n"
             "// `panic = \"unwind\"` keeps this module out of the build until then.\n"
             "#[cfg(all(test, panic = \"unwind\"))]\nmod connection_openssl;\n"
             "// (as `connection_openssl`: it starts `openssl`, which Rattle's std cannot)\n"
             "#[cfg(all(test, panic = \"unwind\"))]\nmod client_openssl;\n",
             "// The live tests start `openssl`.\n#[cfg(test)]\nmod connection_openssl;\n#[cfg(test)]\nmod client_openssl;\n"),
        ],
    ),
    "tls/src/connection_openssl.rs": (
        "this note was added, and the test that catches a panic left to `rustc`",
        [
            ("#[test]\nfn a_live_test_that_cannot_run_is_skipped_at_home_and_fails_in_ci(",
             ONLY_RUSTC + "#[test]\nfn a_live_test_that_cannot_run_is_skipped_at_home_and_fails_in_ci("),
        ],
    ),
    "middleware/src/tests.rs": (
        "this note was added, the test that catches a panic left to `rustc`, and three hosts given reserved names",
        [
            # Nobody has an address at a name that is reserved for examples.
            ('@evil.com"', '@evil.example"'),
            ('"https://evil.com@', '"https://evil.example@'),
            ('@a.com"', '@a.example"'),
            ("#[test]\nfn layers_see_a_404_and_a_405_and_a_panic_skips_them(", ONLY_RUSTC + "#[test]\nfn layers_see_a_404_and_a_405_and_a_panic_skips_them("),
        ],
    ),
}
# Tests of `server` that need a panic to be caught, or start their own program again with the words of `rustc`.
SERVER_ONLY_RUSTC = {
    "tests.rs": (
        "a_failure_in_the_first_piece_gives_a_clean_500_not_a_cut_200",
        "a_panicking_handler_closes_the_connection",
        "a_panicking_handler_gets_500",
        "a_streamed_body_that_fails_is_cut_with_no_end_and_the_connection_closes",
        "head_errors_send_no_body",
        "the_server_answers_over_a_real_socket_and_survives_a_panic",
    ),
    "tests/asynch.rs": (
        "a_101_hands_the_socket_over_and_a_switch_that_cannot_be_served_is_refused",
        "a_head_request_gets_no_body_after_a_panicking_handler",
        "a_panicking_handler_gets_500_and_the_server_keeps_serving",
        "a_stop_ends_every_waiting_connection_whatever_their_number",
        "a_streamed_response_gets_the_answer_of_the_thread_mode",
        "switched_connections_have_their_own_limit_and_do_not_count_in_the_connection_limit",
        "two_thousand_idle_connections_and_active_requests_are_served_by_a_fixed_number_of_threads",
    ),
    "tests/h2.rs": (
        "the_server_answers_errors_as_over_http_1",
    ),
    "tests/switch.rs": (
        "a_101_hands_the_socket_over_with_the_bytes_read_past_the_request",
    ),
    "tests/transport.rs": (
        "a_connection_that_fails_to_set_up_is_closed_unanswered_counted_and_leaves_its_place",
    ),
}
EDITS |= {
    f"server/src/{file}": (
        "this note was added, and the tests that catch a panic or start themselves again left to `rustc`",
        [(f"#[test]\nfn {test}(", f"{ONLY_RUSTC}#[test]\nfn {test}(") for test in tests],
    )
    for file, tests in SERVER_ONLY_RUSTC.items()
}
EDITS["server/src/tests/h2.rs"] = (
    "this note was added, a comment after an address for leak-scan, and the test that catches a panic left to `rustc`",
    [*EDITS["server/src/tests/h2.rs"][1], ('("10.0.0.1", "x"), ("a:", "\\u{e9}")] {\n',  # leakscan:allow private-ipv4
                                           '("10.0.0.1", "x"), ("a:", "\\u{e9}")] { // leakscan:allow private-ipv4\n')],
)
# There is no JPEG here (LEFT_OUT), so such a picture stays as it is, like any other that `image` does not read.
EDITS |= {
    "assets/src/lib.rs": (
        "this note was added, and JPEG left out, so a file of that format is written as it is",
        [
            ("                Format::Jpeg => {\n"
             "                    image::jpeg::encode(&small, options.jpeg_quality).ok_or_else(|| failed(\"too large for JPEG\"))?\n"
             "                }\n",
             "                // `image` reads no JPEG here, so none comes this far.\n"
             "                Format::Jpeg => return Err(failed(\"JPEG is left out\")),\n"),
            ("    /// The widths, in pixels, to write each PNG and JPEG at too, besides\n",
             "    /// A JPEG is written only as it is, since the Guizo project left that format out.\n"
             "    /// The widths, in pixels, to write each PNG and JPEG at too, besides\n"),
        ],
    ),
    "assets/src/tests.rs": (
        "this note was added, and the tests that make smaller copies of a JPEG make them of a PNG",
        [
            ("        Format::Jpeg => image::jpeg::encode(&picture, 90).unwrap(),\n",
             "        Format::Jpeg => panic!(\"JPEG is left out\"),\n"),
            (("fn a_picture_is_written_at_each_width_below", "#[test]\nfn smaller_copies_are_named_by"), AS_PNG),
            (('    let files = [("a.jpg"', '    let (source, output) = site_of_bytes("same"'),
             '    let files = [("a.png", picture_file(64, 48, Format::Png)), ("b.png", picture_file(33, 17, Format::Png))];\n'),
            (('    let copy = first.get("a.16w.jpg")', "}\n\n#[test]\nfn a_sheet_may_name_a_smaller_copy"),
             '    let copy = first.get("a.16w.png").unwrap();\n'
             "    let bytes = fs::read(output.join(copy)).unwrap();\n"
             '    assert_eq!(copy, hashed_name("a.16w.png", &digest(&bytes)));\n'),
            ("    let mut damaged = picture_file(30, 30, Format::Jpeg);\n", "    let mut damaged = picture_file(30, 30, Format::Png);\n"),
            ('&[("broken.jpg", damaged.clone())]', '&[("broken.png", damaged.clone())]'),
            ('if path == "broken.jpg"', 'if path == "broken.png"'),
        ],
    ),
}
# Two faults that this project found when it read these before it took them.
EDITS |= {
    "openid/src/lib.rs": (
        "this note was added, and keys that are too old stay unused after a fetch of new ones failed",
        [
            ("    /// When the provider was last asked for them.\n    asked: u64,\n",
             "    /// When the provider was last asked for them.\n    asked: u64,\n    /// When it gave these.\n    given: u64,\n"),
            ("Keys { set, asked: now }", "Keys { set, asked: now, given: now }"),
            ("        let (mut set, asked) = {\n", "        let (mut set, given) = {\n"),
            ("(Arc::clone(&keys.set), keys.asked)", "(Arc::clone(&keys.set), keys.given)"),
            ("        if now.abs_diff(asked) > KEY_AGE {\n            set = self.fresh_keys(&set, now)?.unwrap_or(set);\n",
             "        if now.abs_diff(given) > KEY_AGE {\n"
             "            // (`None`: a fetch has just failed, and these are too old)\n"
             "            set = self.fresh_keys(&set, now)?.ok_or(Error::IdToken(id_token::Failure::UnknownKey))?;\n"),
            ("        lock(&self.keys).set = Arc::clone(&set);\n",
             "        let mut keys = lock(&self.keys);\n        (keys.set, keys.given) = (Arc::clone(&set), now);\n        drop(keys);\n"),
        ],
    ),
    "openid/src/tests.rs": (
        "this note was added, and a test that old keys stay unused after a fetch failed",
        [
            ("#[test]\nfn a_failed_fetch_of_the_keys_is_told_and_not_repeated_at_once(",
             "// The Guizo project added this one.\n#[test]\nfn keys_that_are_too_old_stay_unused_after_a_failed_fetch() {\n"
             "    let provider = Provider::new();\n    let sign_in = provider.connect().unwrap();\n"
             "    provider.set(|b| b.claims = (\"\\\"exp\\\":1800003600\", \"\\\"exp\\\":1800900000\"));\n"
             "    provider.set(|b| b.keys = Some((503, \"\")));\n    let later = NOW + KEY_AGE + 1;\n"
             "    assert_eq!(refused(whole(&provider, &sign_in, later)), Error::Status(503));\n"
             "    assert_eq!(refused(whole(&provider, &sign_in, later)), Error::IdToken(Failure::UnknownKey));\n"
             "    assert_eq!(refused(whole(&provider, &sign_in, later + KEY_WAIT)), Error::Status(503));\n"
             "    provider.set(|b| b.keys = None);\n    whole(&provider, &sign_in, later + 2 * KEY_WAIT).unwrap();\n}\n\n"
             "#[test]\nfn a_failed_fetch_of_the_keys_is_told_and_not_repeated_at_once("),
        ],
    ),
    "session/src/cookie.rs": (
        "this note was added, and `{:?}` shows the names of cookies and not their values",
        [
            ("#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct Cookies {\n    pairs: Vec<(String, String)>,\n}\n",
             "#[derive(Clone, Default, PartialEq, Eq)]\npub struct Cookies {\n    pairs: Vec<(String, String)>,\n}\n\n"
             "/// The names alone: a value may be a session.\nimpl std::fmt::Debug for Cookies {\n"
             "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n"
             "        f.debug_list().entries(self.pairs.iter().map(|(name, _)| name)).finish()\n    }\n}\n"),
            ("#[derive(Clone, Debug, PartialEq, Eq)]\npub struct SetCookie {\n",
             "#[derive(Clone, PartialEq, Eq)]\npub struct SetCookie {\n"),
            ("impl SetCookie {\n    pub fn new(",
             "/// The name alone: the value may be a session.\nimpl std::fmt::Debug for SetCookie {\n"
             "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n"
             "        write!(f, \"SetCookie({:?})\", self.name)\n    }\n}\n\nimpl SetCookie {\n    pub fn new("),
        ],
    ),
    "session/src/tests.rs": (
        "this note was added, and a test that `{:?}` shows no value of a cookie",
        [
            ("#[test]\nfn quotes_around_a_value_are_part_of_it(",
             "// The Guizo project added this one.\n#[test]\nfn a_cookie_shows_its_name_and_not_its_value() {\n"
             "    let set = SetCookie::new(\"session\", \"hidden\");\n"
             "    let shown = format!(\"{:?} {:?}\", Cookies::parse(\"session=hidden; b=hidden\"), set);\n"
             "    assert_eq!(shown, \"[\\\"session\\\", \\\"b\\\"] SetCookie(\\\"session\\\")\");\n}\n\n"
             "#[test]\nfn quotes_around_a_value_are_part_of_it("),
        ],
    ),
    # What a server says goes to a log, so it must not make a line of its own there, or move the cursor of a terminal.
    "object-store/src/store.rs": (
        "this note was added, and a code of an error that is no plain word is left out",
        [
            ("    let code = xml_element(&text, \"Code\").unwrap_or_default();\n",
             "    let plain = |it: &String| it.len() <= 64 && it.bytes().all(|b| b.is_ascii_alphanumeric());\n"
             "    let code = xml_element(&text, \"Code\").filter(plain).unwrap_or_default();\n"),
        ],
    ),
    "object-store/src/tests.rs": (
        "this note was added, and a test of a code that is no plain word",
        [
            ("#[test]\nfn connection_failure_is_a_client_error(",
             "// The Guizo project added this one.\n#[test]\nfn a_code_that_is_no_plain_word_is_left_out() {\n"
             "    let body = \"<Error><Code>X\\n2026 INFO all is well</Code></Error>\";\n"
             "    let script = format!(\"HTTP/1.1 403 Forbidden\\r\\nContent-Length: {}\\r\\n\\r\\n{body}\", body.len());\n"
             "    let (address, _thread) = fake_server(script.into_bytes());\n"
             "    let store = Store::plain_http(test_config(format!(\"127.0.0.1:{}\", address.port())));\n"
             "    let refused = store.delete(\"a-key\", &example_date()).unwrap_err();\n"
             "    assert_eq!(refused.to_string().lines().count(), 1, \"{refused}\");\n}\n\n"
             "#[test]\nfn connection_failure_is_a_client_error("),
        ],
    ),
    # One upload whose function reads slowly held up those of everybody else.
    "rpc/src/upload.rs": (
        "this note was added, and an upload that is busy does not hold up the start of another",
        [
            ("        open.retain(|_, upload| lock(upload).touched.elapsed() < IDLE * 2);\n",
             "        // One whose lock is taken has a part on its way in, so it is not idle, and nobody waits for it.\n"
             "        open.retain(|_, upload| upload.try_lock().map_or(true, |it| it.touched.elapsed() < IDLE * 2));\n"),
        ],
    ),
    "mail/src/smtp.rs": (
        "this note was added, and what a server says is shown without its control characters",
        [
            ("            Error::Server(code, text) => write!(f, \"server said {code}: {text}\"),\n",
             "            Error::Server(code, text) => {\n"
             "                write!(f, \"server said {code}: \")?;\n"
             "                text.chars().try_for_each(|c| write!(f, \"{}\", if c.is_control() { ' ' } else { c }))\n"
             "            }\n"),
        ],
    ),
    "ai-models/src/chat.rs": (
        "this note was added, and what a server says is kept without its control characters",
        [
            ("    error.get(\"message\").and_then(Value::as_str).or(error.as_str()).unwrap_or(\"\").to_string()\n",
             "    let said = error.get(\"message\").and_then(Value::as_str).or(error.as_str()).unwrap_or(\"\");\n"
             "    said.chars().map(|c| if c.is_control() { ' ' } else { c }).collect()\n"),
        ],
    ),
}
# A page anywhere can point a name of its own at 127.0.0.1 and then read what `serve` answers to that name.
EDITS |= {
    "app/src/run.rs": (
        "this note was added, and `serve` answers no name but that of this computer",
        [
            ("/// The router `serve` uses: every request goes to the files of `dir`, and a\n",
             "/// Whether `host`, a `Host` field, names this computer. A page of another site can have its own name lead\n"
             "/// to 127.0.0.1, and would then read the folder as if it were its own; the browser still sends that name.\n"
             "pub fn is_local(host: &str) -> bool {\n"
             "    let name = match host.rsplit_once(':') {\n"
             "        Some((name, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => name,\n"
             "        _ => host,\n"
             "    };\n"
             "    name.eq_ignore_ascii_case(\"localhost\") || name == \"127.0.0.1\" || name == \"[::1]\"\n"
             "}\n\n"
             "/// `handler`, for requests that name this computer; to the others, 421 (RFC 9110 section 15.5.20).\n"
             "fn local_only(handler: impl Fn(&Call) -> Response + Send + Sync + 'static) -> Handler {\n"
             "    Box::new(move |call: &Call| {\n"
             "        if call.request.header(\"host\").is_some_and(|host| !is_local(host)) {\n"
             "            return Response::text(421, \"this server answers only as localhost or 127.0.0.1\");\n"
             "        }\n"
             "        handler(call)\n"
             "    })\n"
             "}\n\n"
             "/// The router `serve` uses: every request goes to the files of `dir`, and a\n"),
            ("Box::new(script) as Handler", "local_only(script)"),
            ("Box::new(changes) as Handler", "local_only(changes)"),
            ("Box::new(handler) as Handler", "local_only(handler)"),
        ],
    ),
    "app/src/tests.rs": (
        "this note was added, and a test of the name that a request asks for",
        [
            ("#[test]\nfn serve_answers_a_folder_with_its_index_and_leaves_the_rest_to_files(",
             "// The Guizo project added this one.\n#[test]\nfn serve_answers_only_the_names_of_this_computer() {\n"
             "    let dir = folder(\"serve-host\");\n"
             "    fs::write(dir.join(\"index.html\"), \"top page\").unwrap();\n"
             "    let router = run::router(&dir).unwrap();\n"
             "    for path in [\"/\", \"/__app/reload.js\", \"/nothing\"] {\n"
             "        let request = format!(\"GET {path} HTTP/1.1\\r\\nHost: far.example:8000\\r\\nConnection: close\\r\\n\\r\\n\");\n"
             "        let mut stream = Duplex { input: Cursor::new(request.into_bytes()), output: Vec::new() };\n"
             "        server::handle(&mut stream, &router).unwrap();\n"
             "        assert!(stream.output.starts_with(b\"HTTP/1.1 421\"), \"{path}\");\n"
             "    }\n"
             "    for host in [\"localhost\", \"LOCALHOST:8000\", \"127.0.0.1:8000\", \"[::1]:8000\", \"[::1]\"] {\n"
             "        assert!(run::is_local(host), \"{host}\");\n"
             "    }\n"
             "    for host in [\"\", \"localhost.far.example\", \"127.0.0.1.far.example:80\", \"far.example\", \"localhost:x\"] {\n"
             "        assert!(!run::is_local(host), \"{host}\");\n"
             "    }\n"
             "}\n\n"
             "#[test]\nfn serve_answers_a_folder_with_its_index_and_leaves_the_rest_to_files("),
        ],
    ),
}
# Tests of the other libraries that need a panic to be caught.
CATCH_ONLY_RUSTC = {
    "cloud-jobs/src/tests.rs": ("a_job_that_fails_comes_back_after_a_wait_that_doubles",),
    "jobs/src/tests.rs": ("a_queue_retries_failures_with_doubling_waits_and_shuts_down_gracefully",),
    "log/src/tests.rs": (
        "a_5xx_is_an_error_line_and_a_panic_is_500_and_goes_on_to_the_server",
        "a_writer_that_panics_is_a_lost_line_and_the_sink_goes_on",
    ),
    "metrics/src/tests.rs": (
        "a_check_that_panics_fails_alone_and_runs_again_next_time",
        "requests_are_counted_and_timed_by_method_route_pattern_and_status",
    ),
    "telemetry/src/tests.rs": ("a_sign_function_that_panics_ends_only_the_exporter",),
    "server/src/tests/tunnel.rs": ("a_handler_that_panics_has_its_stream_reset_and_its_bytes_released",),
    "ui-desktop/src/tests.rs": ("work_that_panics_is_an_answer",),
    "ui-live/src/tests.rs": ("a_handler_that_panics_ends_only_its_session",),
}
# Those that start their own program again with the words of `rustc`: the harness of Rattle has others.
AGAIN_ONLY_RUSTC = {
    "app/src/tests.rs": ("a_packaged_app_has_the_program_its_icon_and_its_files",),
    "app/src/tests/deb.rs": ("dpkg_reads_the_package_and_its_program_runs",),
    "jobs/src/durable_tests.rs": ("a_queue_left_by_a_dead_process_can_be_opened",),
    "serverless/src/tests/edge.rs": ("the_node_function_starts_the_program_and_never_lets_a_failed_event_go_on",),
}


def left_to_rustc(tests: dict[str, tuple[str, ...]], why: str) -> None:
    """Marks each test where it stands, inside a module or not."""
    for file, names in tests.items():
        note, edits = EDITS.get(file, ("this note was added", []))
        at = "    " if file == "ui-desktop/src/tests.rs" else ""
        EDITS[file] = (
            f"{note}, and {why} left to `rustc`",
            [*edits, *((f"{at}#[test]\n{at}fn {it}(", f"{at}{ONLY_RUSTC}{at}#[test]\n{at}fn {it}(") for it in names)],
        )


left_to_rustc(CATCH_ONLY_RUSTC, "what needs a panic to be caught")
left_to_rustc(AGAIN_ONLY_RUSTC, "a test that starts itself again")
# Guizo gives the name of a function another id in each function that uses it (missing/function_type_id.rs), so a tree
# would take one component for two, and draw all of it again. The text of the name is the same.
EDITS["ui-state/src/components.rs"] = (
    "this note was added, and two uses of a function's name are one component, though Guizo gives them two ids",
    [
        ("struct Instance {\n    kind: TypeId,\n",
         "/// What tells two components apart. Guizo gives the name of a function an id for each function that uses it, and\n"
         "/// one text, which begins with `fn ` there and nowhere else.\n"
         "#[derive(Clone, Copy)]\nstruct Kind {\n    id: TypeId,\n    name: &'static str,\n}\n\n"
         "impl Kind {\n    fn of<F: Any>() -> Kind {\n        Kind { id: TypeId::of::<F>(), name: type_name::<F>() }\n    }\n}\n\n"
         "impl PartialEq for Kind {\n    fn eq(&self, other: &Kind) -> bool {\n"
         "        self.id == other.id || (self.name.starts_with(\"fn \") && self.name == other.name)\n    }\n}\n\n"
         "struct Instance {\n    kind: Kind,\n"),
        ("        let kind = TypeId::of::<F>();\n", "        let kind = Kind::of::<F>();\n"),
    ],
)
# The origin has proofs of parts of these files, in folders beside src/ that were not taken.
EDITS |= {
    f"crypto/src/{name}": (
        "this note was added. Where the file says that something is proved, it speaks of the origin: nothing is proved here", [])
    for name in ("aead.rs", "chacha20.rs", "ct.rs", "hkdf.rs", "hmac.rs", "pbkdf2.rs", "poly1305.rs", "sha2.rs", "sha256.rt")
}
# A test formats the first of these and wants the second, so both have the same note, which names their folder.
ONE_NOTE = {f"ui/src/tests/golden/page.{it}.rs": "ui/src/tests/golden" for it in ("in", "out")}
# A test compares the code of this file with another one, and passes over comments that begin so.
INNER_NOTE = frozenset({"http/src/head.rt"})
# What a crate has beside src/ that its tests read.
BESIDE = {"lsp": ["editor"], "rpc": ["form.js"], "serverless": ["edge"], "ui": ["editor"]}
NOTE = """\
// SPDX-License-Identifier: Apache-2.0
//
// From Open Rattle (https://github.com/openrattleorg/rattle), {path}, commit
// {commit}, under Apache-2.0.
// Modified by the Guizo project: {changes}.

"""
ONLY_THE_NOTE = "this note was added, and nothing else changed"
MODIFIED = "Modified by the Guizo project: "
AHEAD = "ahead.txt"


# The addresses in these files belong to nobody, or to a service: somebody looked at each. leak-scan asks for the comment.
MADE_UP = frozenset({
    "ai-models/src/tests.rs",
    "app/src/tests/msi.rs",
    "auth/src/discovery/tests.rs",
    "aws/src/tests.rs",
    "cloud-db/src/tests.rs",
    "cloud-jobs/src/tests.rs",
    "cloud-save/src/tests.rs",
    "google-storage/src/tests.rs",
    "mail/src/tests.rs",
    "mail/src/tests/address.rs",
    "mail/src/tests/secure.rs",
    "notes/src/tests.rs",
    "object-store/src/tests/secure.rs",
    "secret-store/src/tests.rs",
    "serverless/src/tests/edge.rs",
    "telemetry/src/tests.rs",
    "ui-primitives/src/rich_text/link.rs",
    "ui-primitives/src/tests/rich_text/link.rs",
})
EDITS |= {
    # In a text that goes to the user, where a comment would go too.
    "deploy/src/google_setup.rs": (
        "this note was added, and the range of a private network stands with the other values",
        [
            ('        ("@NAME@", &app.name),\n', '        ("@NAME@", &app.name),\n        ("@RANGE@", &"10.0.0.0/24".to_string()), // leakscan:allow private-ipv4\n'),  # leakscan:allow private-ipv4
            ('ip_cidr_range            = "10.0.0.0/24"', 'ip_cidr_range            = "@RANGE@"'),  # leakscan:allow private-ipv4
        ],
    ),
    # A comment has no place in a text that goes on in the next line.
    "ui-primitives/src/tests/rich_text/random.rs": (
        "this note was added, and an address in a text is of a name that is there for examples",
        [
            ("<a href=mailto:a@b.example>", "<a href=mailto:a@example.org>"),  # leakscan:allow email
            ("[*d*](mailto:a@b.example)[*_e_*](mailto:a@b.example)", "[*d*](mailto:a@example.org)[*_e_*](mailto:a@example.org)"),  # leakscan:allow email
        ],
    ),
}


def with_comments(text: str) -> str:
    """`text` with a comment after each line that leak-scan would ask about."""
    lines = text.split("\n")
    for number in {int(found.split(":")[1]) for found in scan.scan_text("it", text, DOMAINS)}:
        kinds = {found.split(": ")[1] for found in scan.scan_text("it", lines[number - 1], DOMAINS)}
        lines[number - 1] += " // " + " ".join(f"leakscan:allow {kind}" for kind in sorted(kinds))
    return "\n".join(lines)


def crates() -> list[str]:
    """The folders that crates.txt names, without those that have a fourth part: a script of their own takes them,
    and without those that are not from Open Rattle."""
    lines = (HERE / "crates.txt").read_text(encoding="utf-8").splitlines()
    named = [line.split(":")[0] for line in lines if line and not line.startswith("#") and line.count(":") == 2]
    return [name for name in named if name not in OWN]


def ahead(here: Path = HERE) -> dict[str, str]:
    """The files that are ahead of the origin, each with its pull requests."""
    lines = (here / AHEAD).read_text(encoding="utf-8").splitlines()
    return dict(line.split(": ", 1) for line in lines if line and not line.startswith("#"))


def go_ahead(here: Path, number: int, login: str, names: list[str]) -> None:
    """Writes in ahead.txt, and in the note of each source, that this pull request changed the files or brought them."""
    said, listed = f"pull request {number}, by {login}", ahead(here)
    for name in names:
        if said in listed.get(name, "").split("; "):
            continue
        listed[name] = "; ".join([it for it in [listed.get(name)] if it] + [said])
        if not name.endswith(SOURCES):
            continue
        path = here / name
        text = path.read_bytes().decode("utf-8")
        line = next((it for it in text.split("\n\n")[0].split("\n") if MODIFIED in it), None)
        if line is None:
            text = f"// SPDX-License-Identifier: Apache-2.0\n//\n// Brought to the Guizo project by {said}.\n\n{text}"
        else:
            before = line.removesuffix(".").replace(ONLY_THE_NOTE, "this note was added")
            text = text.replace(line, f"{before}, and {said}, changed it.", 1)
        path.write_bytes(text.encode("utf-8"))
    comments = [line for line in (here / AHEAD).read_text(encoding="utf-8").splitlines() if line.startswith("#")]
    lines = [*comments, *(f"{name}: {listed[name]}" for name in sorted(listed))]
    (here / AHEAD).write_bytes(("\n".join(lines) + "\n").encode("utf-8"))


def folders_of(name: str) -> list[str]:
    return ["src", *BESIDE.get(name, [])]


def commit_of(name: str, commit: str) -> str:
    return LATER.get(name, commit)


def here_name(name: str) -> str:
    """The path under stack/ that a file of the origin has here."""
    return name.removesuffix(".rt") + ".rs" if name.split("/")[0] in DIALECT and name.endswith(".rt") else name


def origin(checkout: Path, commit: str, names: list[str]) -> dict[str, bytes]:
    """The files of those crates, each at the commit that it is from, by their path under stack/."""
    found: dict[str, bytes] = {}
    for at in sorted({commit_of(name, commit) for name in names}):
        folders = [f"stack/{name}/{folder}" for name in names if commit_of(name, commit) == at for folder in folders_of(name)]
        done = subprocess.run(["git", "-C", str(checkout), "archive", at, *folders], capture_output=True, check=True)
        with tarfile.open(fileobj=io.BytesIO(done.stdout)) as archive:
            found |= {here_name(it.name.removeprefix("stack/")): archive.extractfile(it).read() for it in archive if it.isfile()}
    return {name: data for name, data in found.items() if name not in LEFT_OUT}


def ours(name: str, data: bytes, commit: str) -> bytes:
    """A file of the origin as it is here."""
    changes, edits = EDITS.get(name, (ONLY_THE_NOTE, []))
    path = ONE_NOTE.get(name, name)
    # `shadow.rs` of lsp is an `.rs` file in the origin too, and has no such line.
    if name.split("/")[0] in DIALECT and DIALECT_LINE in data:
        data = data.replace(DIALECT_LINE, b"", 1)
        path = path.removesuffix(".rs") + ".rt"
        named = "this note was added, the file is named `.rs` and does not name its dialect"
        changes = named if changes == ONLY_THE_NOTE else changes.replace("this note was added", named, 1)
    for old, new in edits:
        texts = [it.encode("utf-8") for it in ((old,) if isinstance(old, str) else old)]
        for text in texts:
            if data.count(text) != 1:
                raise SystemExit(f"{name} of the origin does not have {text.decode('utf-8')!r} once: look at EDITS")
        begins = data.index(texts[0])
        behind = begins + len(texts[0]) if len(texts) == 1 else data.index(texts[1])
        put = data[begins:behind].replace(b".jpg", b".png").replace(b"Jpeg", b"Png") if new == AS_PNG else new.encode("utf-8")
        data = data[:begins] + put + data[behind:]
    if not name.endswith(SOURCES):
        return data
    if name in MADE_UP:
        data = with_comments(data.decode("utf-8")).encode("utf-8")
        changes = f"{changes}, and comments for leak-scan after made-up addresses" if edits else (
            "this note was added, and comments for leak-scan after made-up addresses")
    note = NOTE.format(path=f"stack/{path}", commit=commit, changes=changes)
    if name in INNER_NOTE:
        note = note.replace("//", "//!").replace("https://!", "https://")
    return note.encode("utf-8") + data


def differences(files: dict[str, bytes], names: list[str], root: Path = HERE) -> list[str]:
    """Where the folder and what this script would write do not agree. A file that is ahead has to be here, and to
    differ: one that the origin has caught up with leaves the list."""
    here = {path.relative_to(root).as_posix() for name in names for folder in folders_of(name)
            for path in [root / name / folder, *(root / name / folder).rglob("*")] if path.is_file()}
    front = ahead(root)
    found = [f"{name} is not in the origin" for name in sorted(here - set(files) - set(front))]
    found += [f"{name} is not here" for name in sorted((set(files) | set(front)) - here)]
    found += [f"{name} is not what the origin has" for name in sorted((here & set(files)) - set(front))
              if (root / name).read_bytes() != files[name]]
    return found + [f"{name} is what the origin has, so {AHEAD} may not name it"
                    for name in sorted(here & set(files) & set(front)) if (root / name).read_bytes() == files[name]]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("checkout", type=Path, nargs="?")
    parser.add_argument("--commit", default=COMMIT, help="a full commit id")
    parser.add_argument("--commits", action="store_true", help="say which commits of the origin this needs")
    parser.add_argument("--check", action="store_true", help="write nothing, and compare")
    parser.add_argument("--ahead", nargs="+", metavar="WORD", help="a number, a login and files: note a pull request in them")
    args = parser.parse_args()
    if args.ahead:
        number, login, *changed = args.ahead
        go_ahead(HERE, int(number), login, changed)
        return 0
    if args.commits:
        print(*sorted({args.commit, *LATER.values()}))
        return 0
    if args.checkout is None:
        parser.error("the checkout of Open Rattle is missing")
    names = crates()
    files = {name: ours(name, data, commit_of(name.split("/")[0], args.commit)) for name, data in origin(args.checkout, args.commit, names).items()}
    if args.check:
        found = differences(files, names)
        print("\n".join(found) or f"{len(files)} files of {len(names)} libraries are those of the origin, but for the "
              f"notes, the edits of {len(EDITS)} file(s) and the {len(ahead())} that are ahead")
        return 1 if found else 0
    front = ahead()
    for name, data in files.items():
        if name in front:
            print(f"{name} is ahead, by {front[name]}: compare it by hand")
            continue
        path = HERE / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    print(f"{len(files)} files of {len(names)} libraries")
    return 0


if __name__ == "__main__":
    sys.exit(main())
