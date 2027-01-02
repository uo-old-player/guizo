// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
mod shapes;
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};
use shapes::{Problem, Shape};

/// A point.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Point {
    x_one: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[cfg(feature = "never")]
    gone: DoesNotExist,
    shapes: Vec<Shape>,
}

fn read(t: &str) -> Result<Point, Problem> {
    #[derive(Deserialize)]
    struct Shell { point: Point }
    let c: Shell = serde_json::from_str(t)?;
    if c.point.x_one < 0 { return Err(Problem::Negative { x: c.point.x_one }); }
    Ok(c.point)
}

/// What any crate writes to take text, slices and values alike.
fn quoted<T: ?Sized + Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

/// A map with one entry.
struct Entry<'a>(&'a str, &'a [u8]);

impl Serialize for Entry<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(self.0, self.1)?;
        map.end()
    }
}

fn main() {
    let p = read(r#"{"point":{"xOne":3,"shapes":[{"kind":"circle","radius":2.5},{"kind":"nothing"}]}}"#).unwrap();
    println!("{:?}\n{}", p, serde_json::to_string(&p).unwrap());
    for t in ["{", r#"{"point":{"xOne":-1,"shapes":[]}}"#, r#"{"point":{"xOne":1,"shapes":[],"y":0}}"#] {
        let e = read(t).unwrap_err();
        println!("{} / {}", e, std::error::Error::source(&e).is_some());
    }
    println!("{} {} {}", quoted("a \"b\""), quoted(&[1, 2, 3][..]), quoted(&Entry("bytes", b"xy")));
    println!("{} {}", serde_json::to_string("text").unwrap(), quoted(&String::from("owned")));
    let value = serde_json::json!({"kind": "circle"});
    let kind = &value["kind"];
    println!("{} {} {}", kind == "circle", "square" == kind, value["kind"] == "circle");
}
