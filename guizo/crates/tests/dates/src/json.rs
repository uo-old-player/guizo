// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use chrono::{DateTime, Duration, FixedOffset, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Event {
    day: NaiveDate,
    at: NaiveTime,
    local: NaiveDateTime,
    utc: DateTime<Utc>,
    fixed: DateTime<FixedOffset>,
    #[serde(with = "chrono::serde::ts_seconds")]
    stamp: DateTime<Utc>,
}

pub fn main() {
    let text = r#"{"day":"2026-12-31","at":"23:15:00.250","local":"2026-01-02T03:04:05","utc":"2025-07-09T10:11:12Z","fixed":"2024-02-29T08:00:00-03:00","stamp":1700000000}"#;
    let mut e: Event = serde_json::from_str(text).unwrap();
    println!("{:?}", e);
    e.day = e.day + Duration::days(1);
    e.utc += Duration::hours(30);
    println!("{}", serde_json::to_string(&e).unwrap());
    let bad = serde_json::from_str::<NaiveDate>("\"2025-13-01\"");
    println!("{}", bad.unwrap_err());
    let bad = serde_json::from_str::<DateTime<Utc>>("7");
    println!("{}", bad.unwrap_err());
}
