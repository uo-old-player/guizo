// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Tasks of `tokio`: on one thread and on four, with `join!`, `select!`, timers, channels and files.

mod files;
mod one_thread;
mod select;
mod threads;

fn main() {
    println!("one_thread:");
    one_thread::main();
    println!("select:");
    select::main();
    println!("threads:");
    threads::main();
    println!("files:");
    files::main();
}

// A test in a task, and an ordinary one below a `use super::*`, which is not the `test` of `tokio`.
#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn in_a_task() {
        assert_eq!(tokio::spawn(async { 2 + 2 }).await.unwrap(), 4);
    }

    #[test]
    fn beside_a_task() {
        assert_eq!(std::mem::size_of_val(&one_thread::main), 0);
    }
}
