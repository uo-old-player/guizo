//! Runs many cases in one process, for tests/differential.py.
//!
//! A case is an operation's byte, a length of four bytes, lowest first, and that many bytes.
//! An answer is 1 and what is known of a date, or just 0 where there is none.

use std::io::{self, Read, Write};

use coildate::Date;

/// How the dates with two numbers compare: 1 and whether the first is less, the same and greater, or just 0.
fn compared(data: &[u8]) -> Option<[u8; 3]> {
    let one = Date::from_number(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))?;
    let other = Date::from_number(u32::from_le_bytes([data[4], data[5], data[6], data[7]]))?;
    Some([(one < other) as u8, (one == other) as u8, (one.cmp(&other).is_gt()) as u8])
}

fn run(operation: u8, data: &[u8]) -> Option<Date> {
    match operation {
        0 => Date::new(u16::from_le_bytes([data[0], data[1]]), data[2], data[3]),
        1 => Date::from_number(u32::from_le_bytes([data[0], data[1], data[2], data[3]])),
        2 => Date::read(data),
        _ => panic!("unknown operation"),
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut output: Vec<u8> = Vec::new();
    let mut at = 0;
    while at < input.len() {
        let size = [input[at + 1], input[at + 2], input[at + 3], input[at + 4]];
        let start = at + 5;
        let end = start + u32::from_le_bytes(size) as usize;
        if input[at] == 3 {
            match compared(&input[start..end]) {
                Some(answer) => {
                    output.push(1);
                    output.extend_from_slice(&answer);
                }
                None => output.push(0),
            }
            at = end;
            continue;
        }
        match run(input[at], &input[start..end]) {
            Some(date) => {
                output.push(1);
                output.extend_from_slice(&date.year().to_le_bytes());
                output.push(date.month());
                output.push(date.day());
                output.extend_from_slice(&date.number().to_le_bytes());
                output.push(date.weekday());
                output.extend_from_slice(&date.write());
            }
            None => output.push(0),
        }
        at = end;
    }
    io::stdout().write_all(&output).unwrap();
}
