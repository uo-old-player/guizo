// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The types of a program into text of TOML. A value becomes data here, and `toml` writes the data.

use std::fmt;

use serde::ser::{self, Serialize};
use toml_rustc::Data;

pub(crate) mod edit {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub(crate) enum Error {
        UnsupportedType(Option<&'static str>),
        UnsupportedNone,
        KeyNotString,
        Custom(String),
        /// What the writer of `toml` answered: its message and its `Debug`.
        Written(String, String),
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Error {
    pub(crate) inner: edit::Error,
}

impl Error {
    pub(crate) fn unsupported_type(t: Option<&'static str>) -> Self {
        Error { inner: edit::Error::UnsupportedType(t) }
    }

    pub(crate) fn unsupported_none() -> Self {
        Error { inner: edit::Error::UnsupportedNone }
    }

    pub(crate) fn key_not_string() -> Self {
        Error { inner: edit::Error::KeyNotString }
    }

    fn written(why: toml_rustc::Unwritten) -> Self {
        Error { inner: edit::Error::Written(why.said, why.shown) }
    }
}

impl ser::Error for Error {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Error { inner: edit::Error::Custom(msg.to_string()) }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.inner {
            edit::Error::UnsupportedType(Some(t)) => write!(f, "unsupported {t} type"),
            edit::Error::UnsupportedType(None) => write!(f, "unsupported rust type"),
            edit::Error::UnsupportedNone => "unsupported None value".fmt(f),
            edit::Error::KeyNotString => "map key was not a string".fmt(f),
            edit::Error::Custom(said) | edit::Error::Written(said, _) => said.fmt(f),
        }
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.inner {
            edit::Error::Written(_, shown) => f.write_str(shown),
            inner => fmt::Debug::fmt(inner, f),
        }
    }
}

impl std::error::Error for Error {}

pub fn to_string<T>(value: &T) -> Result<String, Error>
where
    T: Serialize + ?Sized,
{
    toml_rustc::document_text(&value.serialize(Capture)?, false).map_err(Error::written)
}

pub fn to_string_pretty<T>(value: &T) -> Result<String, Error>
where
    T: Serialize + ?Sized,
{
    toml_rustc::document_text(&value.serialize(Capture)?, true).map_err(Error::written)
}

/// The text of one value, which the `Display` of a `Value` writes.
pub(crate) fn value_text<T>(value: &T) -> Result<String, Error>
where
    T: Serialize + ?Sized,
{
    toml_rustc::value_text(&value.serialize(Capture)?).map_err(Error::written)
}

/// A serializer that keeps the calls that it gets.
struct Capture;

/// The parts of a sequence, a map or a struct, until its end.
struct Parts {
    name: String,
    at: u32,
    variant: String,
    items: Vec<Data>,
    pairs: Vec<(Data, Data)>,
    fields: Vec<(String, Data)>,
    key: Option<Data>,
}

impl Parts {
    fn new(name: &str, at: u32, variant: &str) -> Self {
        Parts {
            name: name.to_string(),
            at,
            variant: variant.to_string(),
            items: Vec::new(),
            pairs: Vec::new(),
            fields: Vec::new(),
            key: None,
        }
    }

    fn item<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.items.push(value.serialize(Capture)?);
        Ok(())
    }

    fn field<T: Serialize + ?Sized>(&mut self, key: &str, value: &T) -> Result<(), Error> {
        self.fields.push((key.to_string(), value.serialize(Capture)?));
        Ok(())
    }
}

struct Seq(Parts);
struct Tuple(Parts);
struct TupleStruct(Parts);
struct TupleVariant(Parts);
struct Map(Parts);
struct Struct(Parts);
struct StructVariant(Parts);

macro_rules! scalars {
    ($($method:ident $kind:ty => $variant:ident;)*) => {$(
        fn $method(self, value: $kind) -> Result<Data, Error> {
            Ok(Data::$variant(value))
        }
    )*};
}

impl ser::Serializer for Capture {
    type Ok = Data;
    type Error = Error;
    type SerializeSeq = Seq;
    type SerializeTuple = Tuple;
    type SerializeTupleStruct = TupleStruct;
    type SerializeTupleVariant = TupleVariant;
    type SerializeMap = Map;
    type SerializeStruct = Struct;
    type SerializeStructVariant = StructVariant;

    scalars! {
        serialize_bool bool => Bool;
        serialize_i8 i8 => I8;
        serialize_i16 i16 => I16;
        serialize_i32 i32 => I32;
        serialize_i64 i64 => I64;
        serialize_u8 u8 => U8;
        serialize_u16 u16 => U16;
        serialize_u32 u32 => U32;
        serialize_u64 u64 => U64;
        serialize_f32 f32 => F32;
        serialize_f64 f64 => F64;
        serialize_char char => Char;
    }

    fn serialize_str(self, value: &str) -> Result<Data, Error> {
        Ok(Data::Str(value.to_string()))
    }

    fn serialize_bytes(self, value: &[u8]) -> Result<Data, Error> {
        Ok(Data::Bytes(value.to_vec()))
    }

    fn serialize_none(self) -> Result<Data, Error> {
        Ok(Data::Absent)
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Data, Error> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<Data, Error> {
        Ok(Data::Unit)
    }

    fn serialize_unit_struct(self, name: &'static str) -> Result<Data, Error> {
        Ok(Data::UnitStruct(name.to_string()))
    }

    fn serialize_unit_variant(self, name: &'static str, at: u32, variant: &'static str) -> Result<Data, Error> {
        Ok(Data::UnitVariant(name.to_string(), at, variant.to_string()))
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(self, name: &'static str, value: &T) -> Result<Data, Error> {
        Ok(Data::NewtypeStruct(name.to_string(), Box::new(value.serialize(Capture)?)))
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        name: &'static str,
        at: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Data, Error> {
        let inside = Box::new(value.serialize(Capture)?);
        Ok(Data::NewtypeVariant(name.to_string(), at, variant.to_string(), inside))
    }

    fn serialize_seq(self, _len: Option<usize>) -> Result<Seq, Error> {
        Ok(Seq(Parts::new("", 0, "")))
    }

    fn serialize_tuple(self, _len: usize) -> Result<Tuple, Error> {
        Ok(Tuple(Parts::new("", 0, "")))
    }

    fn serialize_tuple_struct(self, name: &'static str, _len: usize) -> Result<TupleStruct, Error> {
        Ok(TupleStruct(Parts::new(name, 0, "")))
    }

    fn serialize_tuple_variant(
        self,
        name: &'static str,
        at: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<TupleVariant, Error> {
        Ok(TupleVariant(Parts::new(name, at, variant)))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<Map, Error> {
        Ok(Map(Parts::new("", 0, "")))
    }

    fn serialize_struct(self, name: &'static str, _len: usize) -> Result<Struct, Error> {
        Ok(Struct(Parts::new(name, 0, "")))
    }

    fn serialize_struct_variant(
        self,
        name: &'static str,
        at: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<StructVariant, Error> {
        Ok(StructVariant(Parts::new(name, at, variant)))
    }
}

impl ser::SerializeSeq for Seq {
    type Ok = Data;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.0.item(value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::Seq(self.0.items))
    }
}

impl ser::SerializeTuple for Tuple {
    type Ok = Data;
    type Error = Error;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.0.item(value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::Tuple(self.0.items))
    }
}

impl ser::SerializeTupleStruct for TupleStruct {
    type Ok = Data;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.0.item(value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::TupleStruct(self.0.name, self.0.items))
    }
}

impl ser::SerializeTupleVariant for TupleVariant {
    type Ok = Data;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        self.0.item(value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::TupleVariant(self.0.name, self.0.at, self.0.variant, self.0.items))
    }
}

impl ser::SerializeMap for Map {
    type Ok = Data;
    type Error = Error;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), Error> {
        self.0.key = Some(key.serialize(Capture)?);
        Ok(())
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), Error> {
        let key = self.0.key.take().expect("serialize_value called before serialize_key");
        self.0.pairs.push((key, value.serialize(Capture)?));
        Ok(())
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::Map(self.0.pairs))
    }
}

impl ser::SerializeStruct for Struct {
    type Ok = Data;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) -> Result<(), Error> {
        self.0.field(key, value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::Struct(self.0.name, self.0.fields))
    }
}

impl ser::SerializeStructVariant for StructVariant {
    type Ok = Data;
    type Error = Error;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, key: &'static str, value: &T) -> Result<(), Error> {
        self.0.field(key, value)
    }

    fn end(self) -> Result<Data, Error> {
        Ok(Data::StructVariant(self.0.name, self.0.at, self.0.variant, self.0.fields))
    }
}
