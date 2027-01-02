// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use chrono::{
    DateTime, Datelike, Duration, FixedOffset, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc,
    Weekday,
};

pub fn main() {
    let d = NaiveDate::from_ymd_opt(2024, 2, 27).unwrap();
    let later = d + Duration::days(3);
    println!("{} {} {:?} {}", d, later, later.weekday(), later.ordinal());
    println!("{}", later.signed_duration_since(d).num_hours());
    let t = d.and_hms_opt(13, 45, 9).unwrap();
    println!("{}", t.format("%d/%m/%Y %H:%M:%S %A %B %j %%"));
    let p = NaiveDateTime::parse_from_str("2026-12-31 23:59:58", "%Y-%m-%d %H:%M:%S").unwrap();
    println!("{} {} {}", p, p.minute(), p + Duration::seconds(5));
    let u: DateTime<Utc> = Utc.from_utc_datetime(&p);
    println!("{} {} {}", u.to_rfc3339(), u.to_rfc2822(), u.timestamp());
    let z = FixedOffset::west_opt(3 * 3600).unwrap();
    println!("{}", u.with_timezone(&z));
    let q = DateTime::parse_from_rfc3339("2025-06-01T12:00:00+02:00").unwrap();
    println!("{} {}", q.with_timezone(&Utc), q.date_naive());
    println!(
        "{:?}",
        NaiveDate::parse_from_str("31/02/2025", "%d/%m/%Y").map_err(|e| e.to_string())
    );
    println!(
        "{}",
        NaiveDate::from_isoywd_opt(2026, 53, Weekday::Fri).unwrap()
    );
    println!("{}", DateTime::from_timestamp(1_700_000_000, 0).unwrap());
    let mut w = d;
    for _ in 0..3 {
        w = w.succ_opt().unwrap();
    }
    println!(
        "{} {}",
        w,
        w.checked_add_months(chrono::Months::new(14)).unwrap()
    );
}
