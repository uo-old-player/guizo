// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::time::Duration;
use tokio::sync::{mpsc, oneshot};

async fn double(n: u64) -> u64 {
    tokio::time::sleep(Duration::from_millis(2)).await;
    n * 2
}

#[tokio::main(flavor = "current_thread")]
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
}
