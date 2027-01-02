// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use semver::{Version, VersionReq};

pub fn main() {
    let v = Version::parse("1.4.2-rc.1+build.5").unwrap();
    println!(
        "{} {} {} {} {} {}",
        v, v.major, v.minor, v.patch, v.pre, v.build
    );
    let mut all: Vec<Version> = ["1.0.0", "0.9.0", "1.0.0-alpha", "2.3.4", "1.0.0-alpha.1"]
        .iter()
        .map(|s| Version::parse(s).unwrap())
        .collect();
    all.sort();
    for v in &all {
        println!("{}", v);
    }
    let req = VersionReq::parse(">=1.0, <2.0").unwrap();
    println!(
        "{} {:?}",
        req,
        all.iter()
            .filter(|v| req.matches(v))
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
    );
    println!("{}", VersionReq::parse("^0.9").unwrap().matches(&all[0]));
    println!("{}", Version::parse("1.2").unwrap_err());
}
