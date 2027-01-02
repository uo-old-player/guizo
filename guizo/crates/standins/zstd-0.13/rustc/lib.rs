// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `zstd` calls.

pub fn compress(data: &[u8], level: i32) -> Result<Vec<u8>, String> {
    zstd::bulk::compress(data, level).map_err(|why| why.to_string())
}

pub fn decompress(data: &[u8], capacity: usize) -> Result<Vec<u8>, String> {
    zstd::bulk::decompress(data, capacity).map_err(|why| why.to_string())
}

pub fn encode_all(data: &[u8], level: i32) -> Result<Vec<u8>, String> {
    zstd::stream::encode_all(data, level).map_err(|why| why.to_string())
}

pub fn decode_all(data: &[u8]) -> Result<Vec<u8>, String> {
    zstd::stream::decode_all(data).map_err(|why| why.to_string())
}
