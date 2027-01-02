// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use log::{debug, error, info, Level, LevelFilter, Log, Metadata, Record};

struct Out;

impl Log for Out {
    fn enabled(&self, m: &Metadata) -> bool {
        m.level() <= Level::Info
    }
    fn log(&self, r: &Record) {
        if self.enabled(r.metadata()) {
            println!("{} {} {}", r.level(), r.target(), r.args());
        }
    }
    fn flush(&self) {}
}

static OUT: Out = Out;

pub fn main() {
    info!("before");
    log::set_logger(&OUT).unwrap();
    log::set_max_level(LevelFilter::Debug);
    info!("number {}", 6 * 7);
    debug!("hidden");
    error!(target: "net", "failed {:?}", Some(3));
    println!("{} {}", log::max_level(), "warn".parse::<Level>().unwrap());
}
