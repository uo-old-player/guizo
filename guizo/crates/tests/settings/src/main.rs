// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Settings in TOML: read into types and into values, changed, written, and refused with the place of the error.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Settings {
    title: String,
    #[serde(default)]
    verbose: bool,
    ratio: f64,
    ports: Vec<u16>,
    owner: Owner,
    servers: BTreeMap<String, Server>,
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
struct Owner {
    name: Option<String>,
    since: toml::value::Datetime,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
struct Server {
    host: String,
    weight: i64,
}

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case")]
enum Step {
    Wait { seconds: u32 },
    RunIt { command: String, arguments: Vec<String> },
}

const TEXT: &str = r#"
# A comment
title = "Guizo \u00e9 \"bom\""
ratio = 6.25e-1
ports = [80, 0x1F90, 0b11, 8_443,]

[owner]
name = 'C:\nothing\escaped'
since = 2026-12-31T06:30:00-03:00

[servers.alpha]
host = "db.example"
weight = -3

[servers."be ta"]
host = """
two
lines"""
weight = +7

[[steps]]
kind = "wait"
seconds = 5

[[steps]]
kind = "run-it"
command = "make"
arguments = ["-j", "4"]
"#;

fn main() {
    more();
    let settings: Settings = toml::from_str(TEXT).unwrap();
    println!("{settings:?}");
    let text = toml::to_string(&settings).unwrap();
    println!("{text}");
    println!("{}", toml::from_str::<Settings>(&text).unwrap() == settings);
    println!("{}", toml::to_string_pretty(&settings).unwrap());

    let mut table: toml::Table = TEXT.parse().unwrap();
    let ports = table["ports"].as_array().unwrap();
    println!("{} {:?}", ports.len(), ports[1].as_integer());
    println!("{:?}", table["servers"]["alpha"].get("host").and_then(toml::Value::as_str));
    table.insert("extra".to_string(), toml::Value::Array(vec![toml::Value::Float(1.0), toml::Value::Boolean(true)]));
    table.remove("steps");
    println!("{table}");
    let value: toml::Value = toml::from_str("a.b.c = 1\na.b.d = [ { x = 1 }, { x = 2 } ]").unwrap();
    println!("{value:?}");

    for wrong in [
        "title = ",
        "title = \"a\"\ntitle = \"b\"",
        "ports = [1, 2",
        "x = 2026-13-01",
        "title = 3\nratio = 1.0\nports = []",
        "title = \"t\"\nratio = 1.0\nports = [70000]",
        "colour = 1",
        "a = 1 b = 2",
        "s = \"\\q\"",
    ] {
        let error = toml::from_str::<Settings>(wrong).unwrap_err();
        println!("{error}{:?}", error.span());
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Placed {
    name: toml::Spanned<String>,
    list: Vec<toml::Spanned<i64>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Shape {
    Dot,
    Line(i64),
    Pair(i64, i64),
    Area { side: i64 },
}

#[derive(Debug, Deserialize, Serialize)]
struct Drawing {
    shapes: Vec<Shape>,
}

fn more() {
    let placed: Placed = toml::from_str("name = 'é'\nlist = [1, 22]").unwrap();
    println!("{:?} {:?} {:?}", placed.name.span(), placed.name.get_ref(), placed.list);
    println!("{}", toml::to_string(&placed).unwrap());

    let drawing: Drawing = toml::from_str("shapes = ['dot', { line = 2 }, { pair = [1, 2] }, { area = { side = 3 } }]").unwrap();
    println!("{drawing:?}");
    println!("{}{}", toml::to_string(&drawing).unwrap(), toml::to_string_pretty(&drawing).unwrap());
    for wrong in ["shapes = ['blob']", "shapes = [{ area = { side = 3, extra = 1 } }]", "shapes = [{ pair = [1] }]",
        "shapes = [{}]", "shapes = [3]", "shapes = 3", "", "[shapes]\nx = 1", "shapes = [{ line = 'é' }]"]
    {
        let error = toml::from_str::<Drawing>(wrong).unwrap_err();
        println!("{error}{:?} {:?}", error.message(), error);
    }

    let built = toml::toml! {
        title = "built"
        floats = [1.0, -0.0, inf, -inf, nan, 1e30, 5e-10]
        when = [1979-05-27, 07:32:00.5, 1979-05-27T07:32:00Z]
        [server]
        "a key" = "quote \" and \\ back"
        lines = "one\ntwo"
        [[item]]
        id = 1
        [[item]]
        id = 2
    };
    println!("{built}");
    println!("{}", toml::to_string_pretty(&built).unwrap());
    println!("{built:?}");
    for value in built.values() {
        println!("{value} {} {}", value.type_str(), value.is_table());
    }
    println!("{:?}", built.keys().collect::<Vec<_>>());

    let value = toml::Value::try_from(&drawing).unwrap();
    println!("{value}");
    let again: Drawing = value.clone().try_into().unwrap();
    println!("{again:?}");
    let error = value.try_into::<Placed>().unwrap_err();
    println!("{error}{error:?}");
    let mut table = toml::Table::try_from(&drawing).unwrap();
    println!("{:?}", Drawing::deserialize(table.clone()).unwrap());
    table.entry("z").or_insert(toml::Value::from(2));
    table.extend([("a".to_string(), toml::Value::from("first"))]);
    let name = String::from("a");
    println!("{} {} {} {:?}", table.len(), table.contains_key("z"), table[&name], table.get(&name));
    let other: toml::map::Map<String, toml::Value> = toml::map::Map::from_iter([("k".to_string(), 1.5.into())]);
    println!("{other} {}", other == toml::map::Map::new());

    let date: toml::value::Datetime = "2026-12-31T23:59:59.25+05:30".parse().unwrap();
    println!("{date} {:?} {:?}", date.offset, date.time);
    println!("{}", "1979-13-01".parse::<toml::value::Datetime>().unwrap_err());
    println!("{}", toml::from_str::<toml::Table>("a = 1\n[a]").unwrap_err());
    println!("{}", "a = ".parse::<toml::Table>().unwrap_err());
    println!("{}", "[1, ".parse::<toml::Value>().unwrap_err());
    let error = <toml::Table as Deserialize>::deserialize(toml::de::ValueDeserializer::new("3")).unwrap_err();
    println!("{error}");
    println!("{:?}", Drawing::deserialize(toml::Deserializer::new("shapes = []")));
    let custom: toml::de::Error = serde::de::Error::custom("mine");
    println!("{custom}{custom:?}");

    println!("{:?}", toml::to_string(&3));
    println!("{:?}", toml::to_string(&vec![1]));
    println!("{:?}", toml::to_string(&BTreeMap::from([(1, 2)])));
    println!("{:?}", toml::to_string(&BTreeMap::from([("a", u64::MAX)])));
    println!("{:?}", toml::to_string(&BTreeMap::from([("a", vec![None::<u8>])])));
    println!("{:?}", toml::to_string(&BTreeMap::from([("a", ())])));
    println!("{:?}", toml::to_string(&BTreeMap::from([("a", None::<u8>)])));
    println!("{}", toml::to_string(&()).unwrap_err());
    println!("{:?}", toml::Value::try_from(None::<u8>));
    println!("{:?}", toml::Table::try_from(1));
}
