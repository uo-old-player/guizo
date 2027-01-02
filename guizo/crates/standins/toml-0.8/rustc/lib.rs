// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `toml` 0.8 calls: `toml_edit` reads a text into a tree with places, and `toml` writes one.

use std::collections::HashSet;
use std::sync::Mutex;

use serde::ser::{
    Serialize, SerializeMap, SerializeSeq, SerializeStruct, SerializeStructVariant, SerializeTuple,
    SerializeTupleStruct, SerializeTupleVariant, Serializer,
};

pub struct Node {
    pub span: Option<(usize, usize)>,
    pub item: Item,
}

pub struct Key {
    pub name: String,
    pub span: Option<(usize, usize)>,
}

pub enum Item {
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Datetime(String),
    Array(Vec<Node>),
    Table(Vec<(Key, Node)>),
}

pub struct Refused {
    pub message: String,
    pub span: Option<(usize, usize)>,
}

fn place(span: Option<std::ops::Range<usize>>) -> Option<(usize, usize)> {
    span.map(|span| (span.start, span.end))
}

fn refused(why: toml_edit::TomlError) -> Refused {
    Refused { message: why.message().to_string(), span: place(why.span()) }
}

fn table(from: &dyn toml_edit::TableLike, span: Option<std::ops::Range<usize>>) -> Node {
    let entries = from.iter().filter_map(|(name, _)| from.get_key_value(name)).map(|(key, item)| {
        (Key { name: key.get().to_string(), span: place(key.span()) }, node(item))
    });
    Node { span: place(span), item: Item::Table(entries.collect()) }
}

fn value(from: &toml_edit::Value) -> Node {
    let item = match from {
        toml_edit::Value::String(text) => Item::Text(text.value().clone()),
        toml_edit::Value::Integer(number) => Item::Integer(*number.value()),
        toml_edit::Value::Float(number) => Item::Float(*number.value()),
        toml_edit::Value::Boolean(truth) => Item::Boolean(*truth.value()),
        toml_edit::Value::Datetime(when) => Item::Datetime(when.value().to_string()),
        toml_edit::Value::Array(array) => Item::Array(array.iter().map(value).collect()),
        toml_edit::Value::InlineTable(inline) => return table(inline, from.span()),
    };
    Node { span: place(from.span()), item }
}

fn node(from: &toml_edit::Item) -> Node {
    match from {
        toml_edit::Item::Value(one) => value(one),
        toml_edit::Item::Table(one) => table(one, from.span()),
        toml_edit::Item::ArrayOfTables(array) => {
            let tables = array.iter().map(|one| table(one, one.span()));
            Node { span: place(from.span()), item: Item::Array(tables.collect()) }
        }
        toml_edit::Item::None => unreachable!("a table does not give its empty places"),
    }
}

pub fn document(text: &str) -> Result<Node, Refused> {
    let document = toml_edit::ImDocument::parse(text).map_err(refused)?;
    Ok(table(document.as_table(), document.as_table().span()))
}

pub fn single(text: &str) -> Result<Node, Refused> {
    text.parse::<toml_edit::Value>().map(|one| value(&one)).map_err(refused)
}

/// The calls that a value makes to a serializer.
pub enum Data {
    Bool(bool),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    F32(f32),
    F64(f64),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    Absent,
    Unit,
    UnitStruct(String),
    UnitVariant(String, u32, String),
    NewtypeStruct(String, Box<Data>),
    NewtypeVariant(String, u32, String, Box<Data>),
    Seq(Vec<Data>),
    Tuple(Vec<Data>),
    TupleStruct(String, Vec<Data>),
    TupleVariant(String, u32, String, Vec<Data>),
    Map(Vec<(Data, Data)>),
    Struct(String, Vec<(String, Data)>),
    StructVariant(String, u32, String, Vec<(String, Data)>),
}

/// `serde` wants names that live for ever. A program has a fixed number of them.
fn lasting(name: &str) -> &'static str {
    static NAMES: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);
    let mut names = NAMES.lock().unwrap();
    let names = names.get_or_insert_with(HashSet::new);
    if let Some(known) = names.get(name) {
        return known;
    }
    let known: &'static str = Box::leak(name.into());
    names.insert(known);
    known
}

impl Serialize for Data {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self {
            Data::Bool(one) => to.serialize_bool(*one),
            Data::I8(one) => to.serialize_i8(*one),
            Data::I16(one) => to.serialize_i16(*one),
            Data::I32(one) => to.serialize_i32(*one),
            Data::I64(one) => to.serialize_i64(*one),
            Data::U8(one) => to.serialize_u8(*one),
            Data::U16(one) => to.serialize_u16(*one),
            Data::U32(one) => to.serialize_u32(*one),
            Data::U64(one) => to.serialize_u64(*one),
            Data::F32(one) => to.serialize_f32(*one),
            Data::F64(one) => to.serialize_f64(*one),
            Data::Char(one) => to.serialize_char(*one),
            Data::Str(one) => to.serialize_str(one),
            Data::Bytes(one) => to.serialize_bytes(one),
            Data::Absent => to.serialize_none(),
            Data::Unit => to.serialize_unit(),
            Data::UnitStruct(name) => to.serialize_unit_struct(lasting(name)),
            Data::UnitVariant(name, at, variant) => to.serialize_unit_variant(lasting(name), *at, lasting(variant)),
            Data::NewtypeStruct(name, one) => to.serialize_newtype_struct(lasting(name), &**one),
            Data::NewtypeVariant(name, at, variant, one) => {
                to.serialize_newtype_variant(lasting(name), *at, lasting(variant), &**one)
            }
            Data::Seq(all) => {
                let mut seq = to.serialize_seq(Some(all.len()))?;
                for one in all {
                    seq.serialize_element(one)?;
                }
                seq.end()
            }
            Data::Tuple(all) => {
                let mut tuple = to.serialize_tuple(all.len())?;
                for one in all {
                    tuple.serialize_element(one)?;
                }
                tuple.end()
            }
            Data::TupleStruct(name, all) => {
                let mut tuple = to.serialize_tuple_struct(lasting(name), all.len())?;
                for one in all {
                    tuple.serialize_field(one)?;
                }
                tuple.end()
            }
            Data::TupleVariant(name, at, variant, all) => {
                let mut tuple = to.serialize_tuple_variant(lasting(name), *at, lasting(variant), all.len())?;
                for one in all {
                    tuple.serialize_field(one)?;
                }
                tuple.end()
            }
            Data::Map(all) => {
                let mut map = to.serialize_map(Some(all.len()))?;
                for (key, one) in all {
                    map.serialize_key(key)?;
                    map.serialize_value(one)?;
                }
                map.end()
            }
            Data::Struct(name, all) => {
                let mut fields = to.serialize_struct(lasting(name), all.len())?;
                for (key, one) in all {
                    fields.serialize_field(lasting(key), one)?;
                }
                fields.end()
            }
            Data::StructVariant(name, at, variant, all) => {
                let mut fields = to.serialize_struct_variant(lasting(name), *at, lasting(variant), all.len())?;
                for (key, one) in all {
                    fields.serialize_field(lasting(key), one)?;
                }
                fields.end()
            }
        }
    }
}

/// A `toml::ser::Error` as its two texts.
pub struct Unwritten {
    pub said: String,
    pub shown: String,
}

fn unwritten(why: toml::ser::Error) -> Unwritten {
    Unwritten { said: why.to_string(), shown: format!("{why:?}") }
}

pub fn document_text(data: &Data, pretty: bool) -> Result<String, Unwritten> {
    let text = if pretty { toml::to_string_pretty(data) } else { toml::to_string(data) };
    text.map_err(unwritten)
}

pub fn value_text(data: &Data) -> Result<String, Unwritten> {
    let mut to = String::new();
    data.serialize(toml::ser::ValueSerializer::new(&mut to)).map_err(unwritten)?;
    Ok(to)
}
