// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A `File`, or the pipe of another child, as a stream of a `Command`. Rust's own `std` prints the same lines.

use std::fs::File;
use std::os::fd::{AsRawFd, FromRawFd};
use std::process::{Command, Stdio};

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

fn path(name: &str) -> String {
    format!("/tmp/redirects-test-{}-{name}", std::process::id())
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn sh(script: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(script);
    command
}

fn open_descriptors() -> usize {
    std::fs::read_dir("/proc/self/fd").unwrap().count()
}

/// Run as a child of the test: its output and its error are two files, and it hands each to the other stream of a
/// program. It ends by `exit`, which drops nothing, so its own streams stay open to the end.
fn swapped() {
    let mut command = sh("echo out; echo err >&2");
    command.stdout(unsafe { File::from_raw_fd(2) }).stderr(unsafe { File::from_raw_fd(1) });
    let status = command.status().unwrap();
    std::process::exit(status.code().unwrap());
}

/// Run as a child of the test: it closes its input, so that the file that it opens next is descriptor 0.
fn lowest(input: &str, output: &str) {
    drop(unsafe { File::from_raw_fd(0) });
    let file = File::open(input).unwrap();
    let number = file.as_raw_fd();
    let mut command = Command::new("cat");
    command.stdin(file).stdout(File::create(output).unwrap());
    let status = command.status().unwrap();
    println!("descriptor {number}: {:?}", status.code());
    std::process::exit(0);
}

fn main() {
    let words: Vec<String> = std::env::args().collect();
    if words.len() > 1 && words[1].as_str() == "swapped" {
        swapped();
    }
    if words.len() > 3 && words[1].as_str() == "lowest" {
        lowest(&words[2], &words[3]);
    }

    let before = open_descriptors();
    let first = path("first");
    let second = path("second");

    // The output of a program goes to a file.
    let log = File::create(&first).unwrap();
    let status = Command::new("echo").arg("to a file").stdout(log).status().unwrap();
    println!("output to a file: {:?} {:?}", status.code(), read(&first));

    // `output` gives nothing of a stream that goes to a file.
    let mut command = sh("echo out; echo err >&2");
    let output = command.stdout(File::create(&first).unwrap()).output().unwrap();
    println!("output: {:?} {:?} {:?}", text(&output.stdout), text(&output.stderr), read(&first));
    drop(command);

    // The input comes from a file, and the same `Command` runs twice: the file is at its end the second time.
    std::fs::write(&first, "from a file\n").unwrap();
    let mut command = Command::new("cat");
    command.stdin(File::open(&first).unwrap());
    let once = command.output().unwrap();
    let again = command.output().unwrap();
    println!("input from a file: {:?} {:?}", text(&once.stdout), text(&again.stdout));
    drop(command);

    // The same `Command` twice with a file for its output: the second start writes after the first.
    let mut command = Command::new("echo");
    command.arg("line").stdout(File::create(&first).unwrap());
    command.status().unwrap();
    command.status().unwrap();
    println!("twice: {:?}", read(&first));
    drop(command);

    // Output and error in one file, by `try_clone`.
    let log = File::create(&first).unwrap();
    let copy = log.try_clone().unwrap();
    sh("echo one; echo two >&2; echo three").stdout(log).stderr(copy).status().unwrap();
    println!("one file for both: {:?}", read(&first));

    // The two streams trade places.
    let me = std::env::current_exe().unwrap();
    let status = Command::new(me)
        .arg("swapped")
        .stdout(File::create(&first).unwrap())
        .stderr(File::create(&second).unwrap())
        .status()
        .unwrap();
    println!("trade places: {:?} {:?} {:?}", status.code(), read(&first), read(&second));

    // A file that is descriptor 0 already, as the input.
    std::fs::write(&first, "from descriptor 0\n").unwrap();
    let me = std::env::current_exe().unwrap();
    let output = Command::new(me).arg("lowest").arg(&first).arg(&second).output().unwrap();
    println!("lowest: {:?} {:?}", text(&output.stdout), read(&second));

    // The output of one child is the input of another.
    let mut source = sh("echo through; echo more").stdout(Stdio::piped()).spawn().unwrap();
    let output = Command::new("cat").stdin(source.stdout.take().unwrap()).output().unwrap();
    println!("from a child: {:?} {:?}", text(&output.stdout), source.wait().unwrap().code());

    let mut source = sh("echo to the error >&2").stderr(Stdio::piped()).spawn().unwrap();
    let output = Command::new("cat").stdin(source.stderr.take().unwrap()).output().unwrap();
    println!("from its error: {:?} {:?}", text(&output.stdout), source.wait().unwrap().code());

    // One program writes into the input of another. The `Command` holds the pipe until it is dropped.
    let mut sink = Command::new("cat").stdin(Stdio::piped()).stdout(File::create(&first).unwrap()).spawn().unwrap();
    let mut writer = sh("echo into the input");
    writer.stdout(sink.stdin.take().unwrap());
    writer.status().unwrap();
    drop(writer);
    println!("into a child: {:?} {:?}", sink.wait().unwrap().code(), read(&first));

    // A program that is not there, and a `Command` that never starts, keep no descriptor.
    let mut command = Command::new("/no/such/program");
    command.stdout(File::create(&first).unwrap()).stderr(File::create(&second).unwrap());
    println!("missing: {} {}", command.spawn().is_err(), command.spawn().is_err());
    drop(command);
    let mut unused = Command::new("echo");
    unused.stdin(File::open(&first).unwrap());
    drop(unused);
    drop(Stdio::from(File::open(&first).unwrap()));

    std::fs::remove_file(&first).unwrap();
    std::fs::remove_file(&second).unwrap();
    println!("descriptors kept: {}", open_descriptors() == before);
}
