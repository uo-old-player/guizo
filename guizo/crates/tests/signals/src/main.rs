// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `ctrlc` and `wait-timeout`: a handler that sees each signal, and children that end in time or not.

use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

use wait_timeout::ChildExt;

fn main() -> std::io::Result<()> {
    let (send, receive) = channel();
    let mut seen = 0;
    ctrlc::set_handler(move || {
        seen += 1;
        send.send(seen).unwrap();
    })
    .unwrap();
    for _ in 0..3 {
        println!("{}", unsafe { libc::raise(libc::SIGINT) });
        println!("{:?}", receive.recv_timeout(Duration::from_secs(10)));
    }
    let twice = ctrlc::set_handler(|| ()).unwrap_err();
    println!("{twice} {twice:?}");

    let mut quick = Command::new("sh").args(["-c", "exit 3"]).spawn()?;
    println!("{:?}", quick.wait_timeout(Duration::from_secs(20))?.map(|status| status.code()));
    let mut slow = Command::new("sleep").arg("30").spawn()?;
    println!("{:?}", slow.wait_timeout(Duration::from_millis(50))?.map(|status| status.code()));
    slow.kill()?;
    println!("{:?}", slow.wait_timeout(Duration::from_secs(20))?.map(|status| status.code()));
    Ok(())
}
