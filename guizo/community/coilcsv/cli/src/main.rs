//! Runs many cases in one process, for tests/differential.py.
//!
//! A case is an operation's byte, a separator, a length and that many bytes. Reading takes a text and gives 1 and the
//! records, or just 0. Finding the fault takes a text and gives 1 and where it is, or just 0. Writing takes records and
//! gives a length and a text. Records are a number and that many records,
//! each a number and that many fields, each a length and that many bytes. Numbers have four bytes, lowest first.

use std::io::{self, Read, Write};

use coilcsv::{fault, read, write};

fn number(input: &[u8], at: &mut usize) -> usize {
    let bytes = [input[*at], input[*at + 1], input[*at + 2], input[*at + 3]];
    *at += 4;
    u32::from_le_bytes(bytes) as usize
}

fn put_number(output: &mut Vec<u8>, number: usize) {
    output.extend_from_slice(&(number as u32).to_le_bytes());
}

fn records(input: &[u8], at: &mut usize) -> Vec<Vec<Vec<u8>>> {
    let mut records = Vec::new();
    for _ in 0..number(input, at) {
        let mut record = Vec::new();
        for _ in 0..number(input, at) {
            let size = number(input, at);
            record.push(input[*at..*at + size].to_vec());
            *at += size;
        }
        records.push(record);
    }
    records
}

fn put_records(output: &mut Vec<u8>, records: &[Vec<Vec<u8>>]) {
    put_number(output, records.len());
    for record in records {
        put_number(output, record.len());
        for field in record {
            put_number(output, field.len());
            output.extend_from_slice(field);
        }
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut output: Vec<u8> = Vec::new();
    let mut at = 0;
    while at < input.len() {
        let (operation, separator) = (input[at], input[at + 1]);
        at += 2;
        let size = number(&input, &mut at);
        let data = &input[at..at + size];
        at += size;
        assert!(separator != b'"' && separator != b'\r' && separator != b'\n');
        if operation == 0 {
            match read(data, separator) {
                Some(records) => {
                    output.push(1);
                    put_records(&mut output, &records);
                }
                None => output.push(0),
            }
        } else if operation == 2 {
            match fault(data, separator) {
                Some(place) => {
                    output.push(1);
                    put_number(&mut output, place);
                }
                None => output.push(0),
            }
        } else {
            let text = write(&records(data, &mut 0), separator);
            put_number(&mut output, text.len());
            output.extend_from_slice(&text);
        }
    }
    io::stdout().write_all(&output).unwrap();
}
