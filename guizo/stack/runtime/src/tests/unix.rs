// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

use crate::net::{self, UnixListener, UnixStream};
use crate::{block_on, sleep, spawn, timeout, Elapsed};
use std::cell::Cell;
use std::net::Shutdown;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

const LONG: Duration = Duration::from_secs(10);

/// A path for a socket that no other test has.
fn path(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("runtime-{name}-{}.sock", std::process::id()));
    let _ = std::fs::remove_file(&path);
    path
}

#[test]
fn one_thread_serves_two_connections_and_a_clock_at_once() {
    let at = path("two");
    block_on(async {
        let listener = UnixListener::bind(&at).unwrap();
        spawn(async move {
            for _ in 0..2 {
                let (stream, _) = listener.accept().await.unwrap();
                spawn(async move {
                    let mut buffer = [0; 2];
                    while stream.read_exact(&mut buffer).await.is_ok() {
                        if stream.write_all(&buffer).await.is_err() {
                            break;
                        }
                    }
                });
            }
        });
        let ticks = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&ticks);
        spawn(async move {
            loop {
                sleep(Duration::from_millis(2)).await;
                counted.set(counted.get() + 1);
            }
        });
        let mut talks = Vec::new();
        for id in 0..2u8 {
            let at = at.clone();
            talks.push(spawn(async move {
                let stream = UnixStream::connect(at).await.unwrap();
                let mut buffer = [0; 2];
                for round in 0..10u8 {
                    stream.write_all(&[id, round]).await.unwrap();
                    stream.read_exact(&mut buffer).await.unwrap();
                    assert_eq!(buffer, [id, round]);
                    sleep(Duration::from_millis(3)).await;
                }
            }));
        }
        for talk in talks {
            timeout(LONG, talk).await.expect("a talk stopped").unwrap();
        }
        assert!(ticks.get() > 0, "the clock did not run beside the sockets");
    });
    let _ = std::fs::remove_file(&at);
}

#[test]
fn a_stream_reads_to_the_end_that_its_peer_wrote() {
    block_on(async {
        let (one, other) = UnixStream::pair().unwrap();
        let sent = vec![7u8; 1 << 20];
        let length = sent.len();
        let writing = spawn(async move {
            one.write_all(&sent).await.unwrap();
            one.shutdown(Shutdown::Write).unwrap();
        });
        let mut got = Vec::new();
        assert_eq!(timeout(LONG, other.read_to_end(&mut got)).await.unwrap().unwrap(), length);
        writing.await.unwrap();
    });
}

#[test]
fn a_dropped_read_leaves_nothing_waiting_and_loses_no_byte() {
    block_on(async {
        let (one, other) = UnixStream::pair().unwrap();
        let mut buffer = [0; 4];
        assert_eq!(timeout(Duration::from_millis(20), other.read(&mut buffer)).await.unwrap_err(), Elapsed);
        assert_eq!(net::pending(), 0);
        one.write_all(b"late").await.unwrap();
        timeout(LONG, other.read_exact(&mut buffer)).await.unwrap().unwrap();
        assert_eq!(&buffer, b"late");
    });
}

#[test]
fn a_path_with_no_listener_refuses_the_connection() {
    let at = path("none");
    block_on(async {
        let error = timeout(LONG, UnixStream::connect(at)).await.unwrap().err().unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    });
}
