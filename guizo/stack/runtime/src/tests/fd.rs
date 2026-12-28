// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

use crate::fd::AsyncFd;
use crate::future::join;
use crate::{block_on, net, sleep, timeout, Elapsed};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

const LONG: Duration = Duration::from_secs(5);

#[test]
fn a_wait_ends_when_there_is_something_to_read() {
    block_on(async {
        let (one, mut other) = UnixStream::pair().unwrap();
        one.set_nonblocking(true).unwrap();
        let one = AsyncFd::new(one);
        timeout(LONG, one.writable()).await.unwrap().unwrap();
        assert_eq!(timeout(Duration::from_millis(20), one.readable()).await.unwrap_err(), Elapsed);
        assert_eq!(net::pending(), 0);
        other.write_all(b"x").unwrap();
        timeout(LONG, one.readable()).await.unwrap().unwrap();
        let mut buffer = [0; 4];
        let mut reader = one.get_ref();
        assert_eq!(reader.read(&mut buffer).unwrap(), 1);
    });
}

/// The two futures share one task, so the clock of one wakes the other too. The socket blocks: a wait that ended
/// with nothing there would leave the read, and the whole thread, waiting for ever.
#[test]
fn a_wake_for_something_else_does_not_end_the_wait() {
    block_on(async {
        let (one, mut other) = UnixStream::pair().unwrap();
        let one = AsyncFd::new(one);
        let reading = async {
            one.readable().await.unwrap();
            let mut buffer = [0; 4];
            let mut reader = one.get_ref();
            reader.read(&mut buffer).unwrap()
        };
        let writing = async {
            sleep(Duration::from_millis(20)).await;
            sleep(Duration::from_millis(20)).await;
            other.write_all(b"ok").unwrap();
        };
        let (count, ()) = join(reading, writing).await;
        assert_eq!(count, 2);
    });
}
