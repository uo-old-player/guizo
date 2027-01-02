// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use std::io::Cursor;

fn encode(color: png::ColorType, pixels: &[u8], level: png::Compression) -> Result<Vec<u8>, png::EncodingError> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, 16, 12);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(level);
    if color == png::ColorType::Indexed {
        encoder.set_palette(vec![0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]);
    }
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels)?;
    writer.finish()?;
    Ok(out)
}

fn decode(bytes: &[u8], how: png::Transformations) -> Result<String, png::DecodingError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(how);
    let mut reader = decoder.read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let frame = reader.next_frame(&mut pixels)?;
    let sum = pixels.iter().fold(0u64, |a, &b| a.wrapping_mul(31).wrapping_add(b as u64));
    let info = format!("{}x{} {:?} {:?} {}", frame.width, frame.height, frame.color_type, frame.bit_depth, sum);
    reader.finish()?;
    Ok(info)
}

fn main() {
    let kinds = [(png::ColorType::Grayscale, 1), (png::ColorType::Rgb, 3), (png::ColorType::Rgba, 4),
                 (png::ColorType::Indexed, 1)];
    for (color, samples) in kinds {
        let pixels: Vec<u8> = (0..16 * 12 * samples).map(|i| (i * 7 % 13 % 4) as u8).collect();
        for level in [png::Compression::Fast, png::Compression::Default, png::Compression::Best] {
            let file = encode(color, &pixels, level).unwrap();
            println!("{color:?} {level:?} {} {:?}", file.len(), &file[file.len() - 20..]);
            for how in [png::Transformations::IDENTITY, png::Transformations::EXPAND] {
                println!("  {}", decode(&file, how).unwrap());
            }
        }
    }
    let good = encode(png::ColorType::Rgb, &[9; 16 * 12 * 3], png::Compression::Fast).unwrap();
    let mut bad = good.clone();
    bad[20] ^= 1;
    for input in [&b"not a png"[..], &good[..30], &good[..good.len() - 16], &bad[..]] {
        match decode(input, png::Transformations::IDENTITY) {
            Ok(said) => println!("{said}"),
            Err(error) => println!("{error} / {error:?}"),
        }
    }
    match encode(png::ColorType::Rgb, &[1, 2, 3], png::Compression::Default) {
        Ok(file) => println!("{}", file.len()),
        Err(error) => println!("{error}"),
    }

    let text: Vec<u8> = (0..5000u32).map(|i| (i % 251 % 17) as u8).collect();
    let packed = fdeflate::compress_to_vec(&text);
    println!("{} {}", packed.len(), fdeflate::decompress_to_vec(&packed).unwrap() == text);
    println!("{:?}", fdeflate::decompress_to_vec(&packed[..packed.len() / 2]).map(|v| v.len()));
    println!("{:?}", fdeflate::decompress_to_vec(b"\x78\x9c\xff\xff\xff").map(|v| v.len()));
    println!("{:?}", fdeflate::decompress_to_vec_bounded(&packed, 10).map(|v| v.len()).is_err());
}
