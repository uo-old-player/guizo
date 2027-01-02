// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use http::response::Response;
use http::router::Router;
use server::{Call, Handler};

use crate::{supervise, worker};

const LONG: Duration = Duration::from_secs(20);
const PORT: &str = "RESTART_TEST_PORT";

fn router() -> Router<Handler> {
    Router::new()
        .route("GET", "/pid", Box::new(|_: &Call| Response::text(200, &std::process::id().to_string())) as Handler)
        .route("GET", "/panic", Box::new(|call: &Call| -> Response { panic!("a function of the server panics at {}", call.request.path) }) as Handler)
}

/// The body of the answer, or `None` when there is no connection or no answer.
fn get(address: SocketAddr, path: &str) -> Option<String> {
    let mut stream = TcpStream::connect(address).ok()?;
    stream.set_read_timeout(Some(LONG)).unwrap();
    let request = format!("GET {} HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n", path);
    stream.write_all(request.as_bytes()).ok()?;
    let mut answer = String::new();
    stream.read_to_string(&mut answer).ok()?;
    Some(answer.split_once("\r\n\r\n")?.1.to_string())
}

/// Asks for the number of the server's process until one answers that is not `before`.
fn another(address: SocketAddr, before: &str) -> String {
    let began = Instant::now();
    loop {
        if let Some(pid) = get(address, "/pid") {
            if pid != before {
                return pid;
            }
        }
        assert!(began.elapsed() < LONG, "no new server");
        thread::sleep(Duration::from_millis(20));
    }
}

/// This test program again, to run the one test `name`, which finds that it is a worker.
fn again(name: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    // The test program of Rattle is told the test by its arguments, and that of `rustc` by a filter.
    if cfg!(target_env = "") {
        for argument in std::env::args().skip(1) {
            command.arg(argument);
        }
    } else {
        command.arg("--exact");
        command.arg(name);
    }
    command
}

#[test]
fn a_function_that_panics_does_not_end_the_server() {
    if worker() {
        // `rustc` unwinds, and `server` would answer 500. Here a panic has to end the process, as in Rattle.
        #[cfg(panic = "unwind")]
        std::panic::set_hook(Box::new(|_| std::process::abort()));
        let address = format!("127.0.0.1:{}", std::env::var(PORT).unwrap());
        server::serve(TcpListener::bind(address.as_str()).unwrap(), router()).unwrap();
        return;
    }
    // A port that is free now. The worker binds it.
    let address = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
    let mut command = again("tests::a_function_that_panics_does_not_end_the_server");
    command.env(PORT, address.port().to_string());
    let stop = Arc::new(AtomicBool::new(false));
    let stopper = Arc::clone(&stop);
    let supervisor = thread::spawn(move || supervise(&mut command, &stopper));
    let mut pid = another(address, "");
    assert_ne!(pid, std::process::id().to_string());
    let mut count = 0;
    while count < 3 {
        // A worker that served a while is not one that ends as soon as it starts.
        thread::sleep(Duration::from_millis(1200));
        assert_eq!(get(address, "/panic"), None);
        pid = another(address, &pid);
        count += 1;
    }
    stop.store(true, Ordering::SeqCst);
    assert_eq!(supervisor.join().unwrap().unwrap(), 3);
    assert_eq!(get(address, "/pid"), None);
}

#[test]
fn a_worker_that_ends_at_once_is_given_up() {
    let mut command = Command::new("/bin/false");
    let error = supervise(&mut command, &AtomicBool::new(false)).unwrap_err();
    assert_eq!(error.to_string(), "the worker ends as soon as it starts");
}

#[test]
fn a_process_that_nobody_started_is_not_a_worker() {
    assert!(!worker());
}
