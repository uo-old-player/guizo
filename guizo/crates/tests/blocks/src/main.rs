// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `zstd` as any program uses it. For Guizo, `from-cargo` puts a stand-in in its place.

fn main() -> std::io::Result<()> {
    let text: Vec<u8> = (0..20_000u32).flat_map(|i| (i * i % 251).to_le_bytes()).collect();
    for level in [1, 9, 19] {
        let small = zstd::bulk::compress(&text, level)?;
        let sum = small.iter().fold(0u32, |sum, byte| sum.rotate_left(5) ^ u32::from(*byte));
        println!("level {level}: {} of {} bytes, {sum:08x}", small.len(), text.len());
        assert_eq!(zstd::bulk::decompress(&small, text.len())?, text);
    }
    let whole = zstd::encode_all(&text[..], 3)?;
    println!("{}", zstd::stream::decode_all(&whole[..])? == text);
    println!("{:?}", zstd::bulk::decompress(&whole, 10).map_err(|why| why.to_string()));
    println!("{:?}", zstd::decode_all(&b"no frame"[..]).map_err(|why| why.to_string()));
    Ok(())
}
