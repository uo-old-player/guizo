// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// What Unix adds to a `Command`: the name the program sees, its process group, and `exec`. The program starts itself for the last part.

use std::env;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

fn shell(text: &str) -> Command {
    let mut command = Command::new("/bin/sh");
    command.arg("-c").arg(text);
    command
}

fn text_of(command: &mut Command) -> String {
    let output = command.output().unwrap();
    format!("{} {:?}", String::from_utf8_lossy(&output.stdout).trim_end(), output.status.code())
}

/// Whether the shell leads its own group. The fifth field of `stat` is the group.
const LEADS: &str = "read -r pid name state parent group rest < /proc/$$/stat; [ $group = $$ ] && echo leads || echo follows";

fn second_part(step: &str) -> ! {
    let mut command = match step {
        "exec" => {
            let mut command = shell("echo \"in $0 with $ADDED and ${CLEARED-none}\"; exit 5");
            command.arg0("other").arg("name").env("ADDED", "more").env_remove("CLEARED");
            command
        }
        "silent" => {
            let mut command = shell("echo unseen; exit 6");
            command.stdout(Stdio::null());
            command
        }
        "moved" => {
            let mut command = shell("pwd; exit 7");
            command.current_dir("/");
            command
        }
        _ => Command::new("/no/such/program"),
    };
    print!("before ");
    io::stdout().flush().unwrap();
    let error = command.exec();
    println!("still here: {:?}", error.kind());
    std::process::exit(8)
}

fn main() {
    if let Ok(step) = env::var("STEP") {
        second_part(&step);
    }

    // The shell's own first argument, from the kernel. `tr` splits at the zero bytes.
    let first = "tr '\\0' '\\n' < /proc/$$/cmdline | head -n 1";
    println!("{}", text_of(&mut shell(first)));
    println!("{}", text_of(shell(first).arg0("renamed shell")));
    println!("{}", text_of(shell(first).arg0("")));
    println!("{:?}", shell(first).arg0("a\0b").output().map_err(|error| error.kind()).err());

    println!("{}", text_of(&mut shell(LEADS)));
    println!("{}", text_of(shell(LEADS).process_group(0)));
    let mut lead = shell("read line").process_group(0).stdin(Stdio::piped()).spawn().unwrap();
    let joins = format!("read -r pid name state parent group rest < /proc/$$/stat; [ $group = {} ] && echo joined", lead.id());
    println!("{}", text_of(shell(&joins).process_group(lead.id() as i32)));
    drop(lead.stdin.take());
    println!("{:?}", lead.wait().unwrap().code());
    println!("{:?}", shell("echo").process_group(i32::MAX).output().map_err(|error| error.kind()).err());

    let me = env::current_exe().unwrap();
    for step in ["exec", "silent", "moved", "none"] {
        println!("{step}: {}", text_of(Command::new(&me).env("STEP", step).env("CLEARED", "set")));
    }

    // A name for the program does not change which program runs.
    println!("{}", shell("").arg0("x").get_program() == OsStr::new("/bin/sh"));

    // A child sees what `set_var` and `remove_var` did.
    // SAFETY: no foreign code in this program reads the environment.
    unsafe { env::set_var("CHANGED", "by the parent") };
    println!("{}", text_of(&mut shell("echo \"$CHANGED\"")));
    println!("{}", text_of(shell("echo \"$CHANGED\"").env("CHANGED", "by the command")));
    println!("{}", text_of(shell("echo \"${CHANGED-none}\"").env_clear()));
    // SAFETY: as above.
    unsafe { env::remove_var("CHANGED") };
    println!("{}", text_of(&mut shell("echo \"${CHANGED-none}\"")));
}
