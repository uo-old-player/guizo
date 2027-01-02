// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

#[tokio::main(flavor = "current_thread")]
pub async fn main() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<u64>(4);
    tx.send(5).await.unwrap();
    tokio::select! {
        v = rx.recv() => println!("got {:?}", v),
        _ = tokio::time::sleep(std::time::Duration::from_millis(50)) => println!("late"),
    }
}
