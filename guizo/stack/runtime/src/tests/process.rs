// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project for the runtime of Open Rattle:
// https://github.com/openrattleorg/rattle, commit a0582d826dd6f805ca2345c12ac156852eceab3c, under Apache-2.0.

use crate::future::join;
use crate::process::{run, Child, RunError};
use crate::{block_on, spawn, timeout, Elapsed};
use std::process::{Command, Stdio};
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

fn piped_cat() -> Child {
    let mut command = Command::new("cat");
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    Child::spawn(&mut command).unwrap()
}

#[test]
fn a_program_gives_its_status_and_both_outputs() {
    block_on(async {
        let mut command = shell("printf out; printf err >&2; exit 3");
        let output = run(&mut command, LONG, 6).await.unwrap();
        assert_eq!(output.status.code(), Some(3));
        assert_eq!(output.stdout, b"out".to_vec());
        assert_eq!(output.stderr, b"err".to_vec());
    });
}

#[test]
fn a_program_that_never_ends_is_gone_after_the_limit_and_leaves_no_zombie() {
    let at = std::env::temp_dir().join(format!("runtime-process-{}", std::process::id()));
    let script = format!("echo $$ > '{}'; exec sleep 100", at.display());
    block_on(async {
        let mut command = shell(&script);
        let error = run(&mut command, Duration::from_secs(1), 100).await.err().unwrap();
        assert!(matches!(error, RunError::TimedOut));
    });
    let id = std::fs::read_to_string(&at).unwrap();
    assert!(!is_there(id.trim()), "the program is still there");
    let _ = std::fs::remove_file(&at);
}

#[test]
fn a_program_that_writes_without_end_is_stopped_at_the_limit_of_bytes() {
    block_on(async {
        let mut command = Command::new("yes");
        let error = run(&mut command, LONG, 100_000).await.err().unwrap();
        assert!(matches!(error, RunError::TooMuchOutput));
    });
}

#[test]
fn ten_programs_that_sleep_for_a_second_end_in_about_one_second_together() {
    let began = Instant::now();
    block_on(async {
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
    });
    assert!(began.elapsed() >= Duration::from_secs(1));
    assert!(began.elapsed() < Duration::from_secs(5), "they ran one after another");
}

#[test]
fn a_program_that_is_not_there_is_an_error_of_io() {
    block_on(async {
        let mut command = Command::new("/no/such/program");
        let error = run(&mut command, LONG, 100).await.err().unwrap();
        assert!(matches!(error, RunError::Io(inner) if inner.kind() == std::io::ErrorKind::NotFound));
    });
}

#[test]
fn a_task_writes_the_input_while_another_reads_the_output() {
    block_on(async {
        let mut child = piped_cat();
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
    });
}

#[test]
fn a_dropped_read_of_a_pipe_loses_no_byte() {
    block_on(async {
        let mut child = piped_cat();
        let mut stdin = child.stdin.take().unwrap();
        let mut stdout = child.stdout.take().unwrap();
        let mut buffer = [0; 2];
        assert_eq!(timeout(Duration::from_millis(50), stdout.read(&mut buffer)).await.unwrap_err(), Elapsed);
        stdin.write_all(b"late").await.unwrap();
        drop(stdin);
        let mut got = Vec::new();
        loop {
            match timeout(LONG, stdout.read(&mut buffer)).await.unwrap().unwrap() {
                0 => break,
                n => got.extend_from_slice(&buffer[..n]),
            }
        }
        assert_eq!(got, b"late".to_vec());
        assert!(timeout(LONG, child.wait()).await.unwrap().unwrap().success());
    });
}

#[test]
fn a_child_that_is_dropped_is_killed_and_waited_for() {
    block_on(async {
        let mut command = Command::new("sleep");
        command.arg("100");
        let child = Child::spawn(&mut command).unwrap();
        let id = child.id().to_string();
        assert!(is_there(&id));
        drop(child);
        assert!(!is_there(&id));
    });
}
