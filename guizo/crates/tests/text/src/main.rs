// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
use anyhow::{Context, Result};
use serde_json::{json, Value};
static SEVEN: once_cell::sync::Lazy<u32> = once_cell::sync::Lazy::new(|| 7);

fn read(t: &str) -> Result<Value> { serde_json::from_str(t).with_context(|| format!("the text {t:?}")) }
fn main() -> Result<()> {
    let v = read(r#"{"a":[1,2.5,"x\n"],"b":null}"#)?;
    println!("{} {}", v["a"][1], serde_json::to_string_pretty(&v)?);
    println!("{:?}", read("{").map_err(|e| format!("{e:#}")));
    let r = regex::Regex::new(r"(?P<year>\d{4})-(\d{2})")?;
    println!("{:?}", r.captures("from 2026-12 to 2027-01").map(|c| c.name("year").unwrap().as_str().to_string()));
    println!("{}", r.replace_all("2026-12 2027-01", "$2/$year"));
    println!("{} {}", json!({"v": env!("CARGO_PKG_VERSION")}), fast::Rng::with_seed(7).u32(..100));
    println!("{:?} {:?}", shlex::split("a \"b c\" d"), shlex::split("a \"b"));
    println!("{:?} {:?}", shlex::try_join(["a", "b c"]), shlex::bytes::try_join([&b"d e"[..], b"f"]));
    let cell = once_cell::sync::OnceCell::new();
    let mut copied = once_cell::sync::OnceCell::with_value(1);
    println!("{} {}", *SEVEN, cell.get_or_init(|| 3));
    copied.clone_from(&cell);
    let mut local = once_cell::unsync::OnceCell::with_value(1);
    local.clone_from(&once_cell::unsync::OnceCell::new());
    println!("{:?} {:?}", copied.get(), local.get());
    Ok(())
}
#[test] fn two_and_two() { assert_eq!(2 + 2, 4); }
#[test] #[should_panic(expected = "zero")] fn stops() { panic!("it was zero"); }
