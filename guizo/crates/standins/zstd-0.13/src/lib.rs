// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `zstd` 0.13 that take and give whole blocks. `rustc` builds the real crate, and this calls it. What
//! compresses in steps (`Encoder`, `Decoder`) and `zstd_safe` are not here.

use std::io::{self, Read};

fn or_error(done: Result<Vec<u8>, String>) -> io::Result<Vec<u8>> {
    done.map_err(io::Error::other)
}

fn whole<R: Read>(mut source: R) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    source.read_to_end(&mut data)?;
    Ok(data)
}

pub mod bulk {
    use std::io;

    pub fn compress(source: &[u8], level: i32) -> io::Result<Vec<u8>> {
        crate::or_error(zstd_rustc::compress(source, level))
    }

    pub fn decompress(source: &[u8], capacity: usize) -> io::Result<Vec<u8>> {
        crate::or_error(zstd_rustc::decompress(source, capacity))
    }
}

pub mod stream {
    use std::io::{self, Read, Write};

    pub fn encode_all<R: Read>(source: R, level: i32) -> io::Result<Vec<u8>> {
        crate::or_error(zstd_rustc::encode_all(&crate::whole(source)?, level))
    }

    pub fn decode_all<R: Read>(source: R) -> io::Result<Vec<u8>> {
        crate::or_error(zstd_rustc::decode_all(&crate::whole(source)?))
    }

    pub fn copy_encode<R: Read, W: Write>(source: R, mut destination: W, level: i32) -> io::Result<()> {
        destination.write_all(&encode_all(source, level)?)
    }

    pub fn copy_decode<R: Read, W: Write>(source: R, mut destination: W) -> io::Result<()> {
        destination.write_all(&decode_all(source)?)
    }
}

pub use stream::{decode_all, encode_all};

/// The level that stands for the default one, as in the real crate.
pub const DEFAULT_COMPRESSION_LEVEL: i32 = 3;
