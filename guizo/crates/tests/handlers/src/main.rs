// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use signal_hook_registry::{register, register_sigaction, unregister};

fn main() {
    let first = Arc::new(AtomicUsize::new(0));
    let second = Arc::new(AtomicUsize::new(0));
    let (a, b) = (first.clone(), second.clone());
    // Each action only adds to an atomic, which a signal handler may do.
    let one = unsafe { register(libc::SIGUSR1, move || { a.fetch_add(1, Ordering::SeqCst); }) }.unwrap();
    let two = unsafe {
        register_sigaction(libc::SIGUSR1, move |info| { b.fetch_add(info.si_signo as usize, Ordering::SeqCst); })
    }
    .unwrap();
    let raise = || assert_eq!(unsafe { libc::raise(libc::SIGUSR1) }, 0);
    raise();
    raise();
    println!("{} {}", first.load(Ordering::SeqCst), second.load(Ordering::SeqCst));
    println!("{} {}", unregister(one), unregister(one));
    raise();
    println!("{} {}", first.load(Ordering::SeqCst), second.load(Ordering::SeqCst));
    println!("{}", unregister(two));
    raise();
    println!("still here {}", second.load(Ordering::SeqCst));
    match unsafe { register(1000, || {}) } {
        Ok(_) => println!("registered"),
        Err(error) => println!("{:?} {error}", error.kind()),
    }
}
