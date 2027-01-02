//! Runs many cases in one process, for tests/differential.py.
//!
//! A case is a letter, a string and a number. The length goes before a string, and all numbers have eight bytes, the
//! lowest first. Where there may be no answer, 1 goes before one, and 0 stands for none.

use std::io::{self, Read, Write};

use coilproto::{
    Field, Value, fold, last, push_field, push_fixed32s, push_fixed64s, push_varints, read_field, read_fields,
    read_fixed32s, read_fixed64s, read_varints, unfold,
};

fn number(input: &[u8], at: &mut usize) -> u64 {
    let mut bytes = [0; 8];
    for index in 0..8 {
        bytes[index] = input[*at + index];
    }
    *at += 8;
    u64::from_le_bytes(bytes)
}

fn put(output: &mut Vec<u8>, number: u64) {
    output.extend_from_slice(&number.to_le_bytes());
}

fn put_string(output: &mut Vec<u8>, string: &[u8]) {
    put(output, string.len() as u64);
    output.extend_from_slice(string);
}

fn put_value(output: &mut Vec<u8>, value: Value) {
    match value {
        Value::Varint(number) => {
            output.push(b'v');
            put(output, number);
        }
        Value::Fixed64(number) => {
            output.push(b'l');
            put(output, number);
        }
        Value::Bytes(content) => {
            output.push(b'b');
            put_string(output, content);
        }
        Value::Fixed32(number) => {
            output.push(b's');
            put(output, number as u64);
        }
    }
}

fn message(output: &mut Vec<u8>, bytes: &[u8], wanted: u64) {
    match read_field(bytes) {
        Some((_, rest)) => {
            output.push(1);
            put(output, rest.len() as u64);
        }
        None => output.push(0),
    }
    let Some(fields) = read_fields(bytes) else {
        output.push(0);
        return;
    };
    output.push(1);
    put(output, fields.len() as u64);
    let mut again = Vec::new();
    for index in 0..fields.len() {
        let field: Field = fields[index];
        put(output, field.number as u64);
        put_value(output, field.value);
        if field.number >= 1 && field.number < 0x2000_0000 {
            push_field(&mut again, &field);
        }
    }
    put_string(output, &again);
    match last(&fields, (wanted % 0x1_0000_0000) as u32) {
        Some(value) => {
            output.push(1);
            put_value(output, value);
        }
        None => output.push(0),
    }
}

fn lists(output: &mut Vec<u8>, bytes: &[u8]) {
    match read_varints(bytes) {
        Some(numbers) => {
            output.push(1);
            put(output, numbers.len() as u64);
            for index in 0..numbers.len() {
                put(output, numbers[index]);
            }
            let mut again = Vec::new();
            push_varints(&mut again, &numbers);
            put_string(output, &again);
        }
        None => output.push(0),
    }
    match read_fixed32s(bytes) {
        Some(numbers) => {
            output.push(1);
            put(output, numbers.len() as u64);
            for index in 0..numbers.len() {
                put(output, numbers[index] as u64);
            }
            let mut again = Vec::new();
            push_fixed32s(&mut again, &numbers);
            put_string(output, &again);
        }
        None => output.push(0),
    }
    match read_fixed64s(bytes) {
        Some(numbers) => {
            output.push(1);
            put(output, numbers.len() as u64);
            for index in 0..numbers.len() {
                put(output, numbers[index]);
            }
            let mut again = Vec::new();
            push_fixed64s(&mut again, &numbers);
            put_string(output, &again);
        }
        None => output.push(0),
    }
}

fn main() {
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut output: Vec<u8> = Vec::new();
    let mut at = 0;
    while at < input.len() {
        let letter = input[at];
        at += 1;
        let size = number(&input, &mut at) as usize;
        let bytes = input[at..at + size].to_vec();
        at += size;
        let number = number(&input, &mut at);
        match letter {
            b'm' => message(&mut output, &bytes, number),
            b'l' => lists(&mut output, &bytes),
            _ => {
                put(&mut output, unfold(number).cast_unsigned());
                put(&mut output, fold(number.cast_signed()));
            }
        }
    }
    io::stdout().write_all(&output).unwrap();
}
