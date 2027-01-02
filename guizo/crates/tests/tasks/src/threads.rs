// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

async fn double(n: u64) -> u64 {
    tokio::time::sleep(Duration::from_millis(2)).await;
    n * 2
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
pub async fn main() {
    let (tx, mut rx) = mpsc::channel::<u64>(4);
    let (done_tx, done_rx) = oneshot::channel::<String>();
    let producer = tokio::spawn(async move {
        for i in 1..=10 {
            tx.send(double(i).await).await.unwrap();
        }
        10u64
    });
    let consumer = tokio::spawn(async move {
        let mut total = 0;
        while let Some(v) = rx.recv().await {
            total += v;
        }
        done_tx.send(format!("total {}", total)).unwrap();
    });
    println!("{}", done_rx.await.unwrap());
    println!("{}", producer.await.unwrap());
    consumer.await.unwrap();
    let (a, b) = tokio::join!(double(20), double(30));
    println!("{} {}", a, b);
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_millis(5)) => println!("short"),
        _ = tokio::time::sleep(Duration::from_millis(500)) => println!("long"),
    }
    let late = tokio::time::timeout(
        Duration::from_millis(5),
        tokio::time::sleep(Duration::from_secs(5)),
    )
    .await;
    println!("timed out: {}", late.is_err());
    let shared = std::sync::Arc::new(tokio::sync::Mutex::new(0u64));
    let mut set = tokio::task::JoinSet::new();
    for i in 0..200u64 {
        let shared = shared.clone();
        set.spawn(async move {
            tokio::task::yield_now().await;
            *shared.lock().await += i;
            i
        });
    }
    let mut joined = 0;
    while let Some(r) = set.join_next().await {
        joined += r.unwrap();
    }
    println!("{} {}", joined, *shared.lock().await);
    let h = tokio::task::spawn_blocking(|| (1..=100u64).sum::<u64>());
    println!("{}", h.await.unwrap());
}
