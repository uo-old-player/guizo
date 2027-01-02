// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

#[tokio::main(flavor = "current_thread")]
pub async fn main() {
    let dir = std::env::temp_dir().join(format!("gz-fsx-{}", std::process::id()));
    tokio::fs::create_dir_all(&dir).await.unwrap();
    let file = dir.join("a.txt");
    tokio::fs::write(&file, b"one\ntwo\n").await.unwrap();
    print!("{}", tokio::fs::read_to_string(&file).await.unwrap());
    println!("{}", tokio::fs::metadata(&file).await.unwrap().len());
    tokio::fs::rename(&file, dir.join("b.txt")).await.unwrap();
    println!("{}", tokio::fs::read(&file).await.is_err());
    tokio::fs::remove_dir_all(&dir).await.unwrap();
}
