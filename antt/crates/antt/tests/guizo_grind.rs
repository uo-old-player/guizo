// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0
// Modified by the Guizo project: the test of correction report-values of guizo/registry/corrections.toml, by Rishi Jindal, in a file
// of its own.

//! The values at which a goal of `grind` fails: the report has all that the tactic hands over, and the message names some.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

const HEAD: &str = "from Prim.Native.Nat use ℕ, ◌+◌, ◌<◌
from Prim.Native.Nat.Arith use arith

";

/// `antt report Lib.antt` in a project of this one text, as in grind.rs.
fn report(text: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let dir = tmp.join(format!("guizo-grind-{}", common::unique()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // (slashes: a backslash is no letter of a JSON string)
    let at = |p: &str| root.join(p).display().to_string().replace('\\', "/");
    let project = format!(
        r#"{{ "name": "scratch", "src": ".", "native-extensions": ["nat"],
  "mounts": {{ "native": "{}", "std": "{}" }} }}"#,
        at("lib/native"),
        at("lib"),
    );
    std::fs::write(dir.join("antt-project.json"), project).unwrap();
    std::fs::write(dir.join("Lib.antt"), text).unwrap();
    let out = Command::new(common::antt_program())
        .env("ANTT_CACHE_DIR", dir.join("cache"))
        .arg("report")
        .arg(dir.join("Lib.antt"))
        .output()
        .expect("antt runs");
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// Only all zeros refute these goals. The tactic hands over at most 24 rows.
#[test]
fn a_refusal_keeps_values_that_the_message_leaves_out() {
    // Variables, pairs in the report, pairs in the message.
    let cases = [(12, 12, 12), (13, 13, 13), (14, 14, 12), (25, 24, 12)];
    let mut text = HEAD.to_owned();
    for (n, _, _) in cases {
        let vars: Vec<_> = (0..n).map(|i| format!("x{i}")).collect();
        let (names, sum) = (vars.join(" "), vars.join(" + "));
        text += &format!("g{n} : ({names} : ℕ) → 0 < {sum}\ng{n} {names} = grind arith\n\n");
    }
    let out = report(&text);
    assert_eq!(out.status.code(), Some(1));
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).expect("a report");
    assert_eq!(doc["verdict"], "rejected:user");
    let declarations = doc["declarations"].as_array().expect("declarations");
    for (n, kept, shown) in cases {
        let name = format!("g{n}");
        let d = declarations
            .iter()
            .find(|d| d["name"] == name)
            .expect(&name);
        assert_eq!(d["status"], "rejected", "{name}");
        let error = &d["errors"][0];
        assert_eq!(error["matter"]["code"], "grind-goal-fails", "{error}");
        let at = &error["matter"]["found"]["at"];
        let values = at["values"].as_array().expect("values");
        assert_eq!(values.len(), kept, "{name}");
        assert_eq!(at["more"], n - kept, "{name}");
        let printed = |term: &serde_json::Value| {
            let i = term["term"].as_u64().expect("term index") as usize;
            error["terms"][i]["text"].as_str().expect("term text")
        };
        for (i, pair) in values.iter().enumerate() {
            assert_eq!(printed(&pair["term"]), format!("x{i}"), "{name}");
            assert_eq!(printed(&pair["value"]), "0", "{name}");
        }
        let words = error["message"].as_str().expect("message");
        assert_eq!(words.matches("` = `").count(), shown, "{words}");
        if n > shown {
            assert!(
                words.contains(&format!("and {} more terms", n - shown)),
                "{words}"
            );
        } else {
            assert!(!words.contains("more terms"), "{words}");
        }
    }
}
