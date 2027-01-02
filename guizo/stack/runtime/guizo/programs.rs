// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

//! What `runtime` does that only `build --unproved` of Rattle links: programs, and `Signals`, which only the library
//! of Rattle has. guizo/ci/async.sh builds it with guizo/stack/build.sh and compares what it prints.

use runtime::fd::AsyncFd;
use runtime::future::join;
use runtime::net::UnixStream;
use runtime::process::{run, Child, RunError};
use runtime::{block_on, spawn, timeout};
use std::process::{Command, Stdio};
use std::signal::{Signal, Signals};
use std::time::{Duration, Instant};

const LONG: Duration = Duration::from_secs(20);

fn shell(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(script);
    command
}

/// Linux has this folder for a program that runs or is a zombie.
fn is_there(id: &str) -> bool {
    std::fs::metadata(format!("/proc/{id}")).is_ok()
}

async fn signal_beside_a_socket(signals: Signals) {
    let waiting = spawn(async move {
        let signals = AsyncFd::new(signals);
        signals.readable().await.unwrap();
        signals.get_ref().wait().unwrap()
    });
    let (one, other) = UnixStream::pair().unwrap();
    spawn(async move {
        let mut buffer = [0; 1];
        while other.read_exact(&mut buffer).await.is_ok() {
            if other.write_all(&buffer).await.is_err() {
                break;
            }
        }
    });
    let mut buffer = [0; 1];
    for round in 0..10u8 {
        one.write_all(&[round]).await.unwrap();
        timeout(LONG, one.read_exact(&mut buffer)).await.unwrap().unwrap();
        assert_eq!(buffer, [round]);
    }
    let mut kill = shell(&format!("kill -USR1 {}", std::process::id()));
    assert!(run(&mut kill, LONG, 100).await.unwrap().status.success());
    assert_eq!(timeout(LONG, waiting).await.unwrap().unwrap(), Signal::User1);
    println!("a task waited for a signal while another served a socket");
}

async fn limits() {
    let output = run(&mut shell("printf out; printf err >&2; exit 3"), LONG, 6).await.unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(output.stdout, b"out".to_vec());
    assert_eq!(output.stderr, b"err".to_vec());
    println!("a program gave its status and both outputs");

    let at = std::env::temp_dir().join(format!("runtime-guizo-{}", std::process::id()));
    let mut endless = shell(&format!("echo $$ > '{}'; exec sleep 100", at.display()));
    let error = run(&mut endless, Duration::from_secs(1), 100).await.err().unwrap();
    assert!(matches!(error, RunError::TimedOut));
    let id = std::fs::read_to_string(&at).unwrap();
    assert!(!is_there(id.trim()), "the program is still there");
    let _ = std::fs::remove_file(&at);
    println!("a program that never ends was gone after the limit");

    let error = run(&mut Command::new("yes"), LONG, 100_000).await.err().unwrap();
    assert!(matches!(error, RunError::TooMuchOutput));
    println!("a program that writes without end was stopped at the limit");
}

async fn ten_at_once() {
    let began = Instant::now();
    let mut sleeping = Vec::new();
    for _ in 0..10 {
        sleeping.push(spawn(async {
            let mut command = Command::new("sleep");
            command.arg("1");
            run(&mut command, LONG, 100).await.unwrap().status.success()
        }));
    }
    for one in sleeping {
        assert!(one.await.unwrap());
    }
    assert!(began.elapsed() < Duration::from_secs(5), "they ran one after another");
    println!("ten programs that sleep for a second ended together");
}

async fn pipes() {
    let mut command = Command::new("cat");
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut child = Child::spawn(&mut command).unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let sent = vec![7u8; 1 << 20];
    let length = sent.len();
    let writing = spawn(async move {
        stdin.write_all(&sent).await.unwrap();
    });
    let mut got = Vec::new();
    let (read, status) = timeout(LONG, join(stdout.read_to_end(&mut got), child.wait())).await.unwrap();
    assert_eq!(read.unwrap(), length);
    assert!(status.unwrap().success());
    writing.await.unwrap();
    println!("a megabyte went through the pipes of a child");

    let mut command = Command::new("sleep");
    command.arg("100");
    let child = Child::spawn(&mut command).unwrap();
    let id = child.id().to_string();
    assert!(is_there(&id));
    drop(child);
    assert!(!is_there(&id));
    println!("a child that was dropped is gone");
}

fn main() {
    // Before any thread, as `Signals` asks.
    let signals = Signals::new(&[Signal::User1]).unwrap();
    block_on(async move {
        signal_beside_a_socket(signals).await;
        limits().await;
        ten_at_once().await;
        pipes().await;
    });
}
