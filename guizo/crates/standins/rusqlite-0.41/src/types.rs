// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The values of SQLite, and how they go from and to those of Rust.

use std::borrow::Cow;
use std::error;
use std::fmt;
use std::str::Utf8Error;

use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Null;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Null,
    Integer,
    Real,
    Text,
    Blob,
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Type::Null => "Null",
            Type::Integer => "Integer",
            Type::Real => "Real",
            Type::Text => "Text",
            Type::Blob => "Blob",
        };
        f.pad(name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl Value {
    pub fn data_type(&self) -> Type {
        ValueRef::from(self).data_type()
    }
}

impl From<Null> for Value {
    fn from(_: Null) -> Value {
        Value::Null
    }
}

impl From<String> for Value {
    fn from(text: String) -> Value {
        Value::Text(text)
    }
}

impl From<Vec<u8>> for Value {
    fn from(bytes: Vec<u8>) -> Value {
        Value::Blob(bytes)
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(maybe: Option<T>) -> Value {
        match maybe {
            Some(value) => value.into(),
            None => Value::Null,
        }
    }
}

macro_rules! integer_values {
    ($($t:ty)*) => {$(
        impl From<$t> for Value {
            fn from(n: $t) -> Value {
                Value::Integer(n as i64)
            }
        }
    )*};
}

integer_values!(bool i8 i16 i32 i64 isize u8 u16 u32);

impl From<f32> for Value {
    fn from(x: f32) -> Value {
        Value::Real(f64::from(x))
    }
}

impl From<f64> for Value {
    fn from(x: f64) -> Value {
        Value::Real(x)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValueRef<'a> {
    Null,
    Integer(i64),
    Real(f64),
    Text(&'a [u8]),
    Blob(&'a [u8]),
}

impl<'a> From<&'a Value> for ValueRef<'a> {
    fn from(value: &'a Value) -> ValueRef<'a> {
        match value {
            Value::Null => ValueRef::Null,
            Value::Integer(n) => ValueRef::Integer(*n),
            Value::Real(x) => ValueRef::Real(*x),
            Value::Text(text) => ValueRef::Text(text.as_bytes()),
            Value::Blob(bytes) => ValueRef::Blob(bytes),
        }
    }
}

impl<'a> ValueRef<'a> {
    pub fn data_type(&self) -> Type {
        match self {
            ValueRef::Null => Type::Null,
            ValueRef::Integer(_) => Type::Integer,
            ValueRef::Real(_) => Type::Real,
            ValueRef::Text(_) => Type::Text,
            ValueRef::Blob(_) => Type::Blob,
        }
    }

    pub fn as_i64(&self) -> FromSqlResult<i64> {
        match *self {
            ValueRef::Integer(n) => Ok(n),
            _ => Err(FromSqlError::InvalidType),
        }
    }

    pub fn as_f64(&self) -> FromSqlResult<f64> {
        match *self {
            ValueRef::Real(x) => Ok(x),
            _ => Err(FromSqlError::InvalidType),
        }
    }

    pub fn as_str(&self) -> FromSqlResult<&'a str> {
        match *self {
            ValueRef::Text(text) => match std::str::from_utf8(text) {
                Ok(text) => Ok(text),
                Err(why) => Err(FromSqlError::Utf8Error(why)),
            },
            _ => Err(FromSqlError::InvalidType),
        }
    }

    pub fn as_blob(&self) -> FromSqlResult<&'a [u8]> {
        match *self {
            ValueRef::Blob(bytes) => Ok(bytes),
            _ => Err(FromSqlError::InvalidType),
        }
    }

    pub fn as_bytes(&self) -> FromSqlResult<&'a [u8]> {
        match *self {
            ValueRef::Text(bytes) | ValueRef::Blob(bytes) => Ok(bytes),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum FromSqlError {
    InvalidType,
    OutOfRange(i64),
    Utf8Error(Utf8Error),
    InvalidBlobSize { expected_size: usize, blob_size: usize },
    Other(Box<dyn error::Error + Send + Sync + 'static>),
}

pub type FromSqlResult<T> = std::result::Result<T, FromSqlError>;

impl From<Utf8Error> for FromSqlError {
    fn from(why: Utf8Error) -> FromSqlError {
        FromSqlError::Utf8Error(why)
    }
}

impl fmt::Display for FromSqlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FromSqlError::InvalidType => write!(f, "Invalid type"),
            FromSqlError::OutOfRange(n) => write!(f, "Value {n} out of range"),
            FromSqlError::Utf8Error(why) => fmt::Display::fmt(why, f),
            FromSqlError::InvalidBlobSize { expected_size, blob_size } => {
                write!(f, "Cannot read {expected_size} byte value out of {blob_size} byte blob")
            }
            FromSqlError::Other(why) => fmt::Display::fmt(why, f),
        }
    }
}

impl error::Error for FromSqlError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            FromSqlError::Utf8Error(why) => Some(why),
            FromSqlError::Other(why) => Some(&**why),
            _ => None,
        }
    }
}

pub trait FromSql: Sized {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self>;
}

macro_rules! from_sql_integral {
    ($($t:ident)*) => {$(
        impl FromSql for $t {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<$t> {
                let n = value.as_i64()?;
                <$t>::try_from(n).map_err(|_| FromSqlError::OutOfRange(n))
            }
        }
    )*};
}

from_sql_integral!(i8 i16 i32 isize u8 u16 u32);

impl FromSql for i64 {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<i64> {
        value.as_i64()
    }
}

impl FromSql for f64 {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<f64> {
        match value {
            ValueRef::Integer(n) => Ok(n as f64),
            ValueRef::Real(x) => Ok(x),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

impl FromSql for f32 {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<f32> {
        match value {
            ValueRef::Integer(n) => Ok(n as f32),
            ValueRef::Real(x) => Ok(x as f32),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

impl FromSql for bool {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<bool> {
        value.as_i64().map(|n| n != 0)
    }
}

impl FromSql for String {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<String> {
        value.as_str().map(String::from)
    }
}

impl FromSql for Vec<u8> {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Vec<u8>> {
        value.as_blob().map(|bytes| bytes.to_vec())
    }
}

impl<const N: usize> FromSql for [u8; N] {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<[u8; N]> {
        let bytes = value.as_blob()?;
        bytes.try_into().map_err(|_| FromSqlError::InvalidBlobSize { expected_size: N, blob_size: bytes.len() })
    }
}

impl<T: FromSql> FromSql for Option<T> {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Option<T>> {
        match value {
            ValueRef::Null => Ok(None),
            _ => T::column_result(value).map(Some),
        }
    }
}

impl FromSql for Value {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Value> {
        Ok(match value {
            ValueRef::Null => Value::Null,
            ValueRef::Integer(n) => Value::Integer(n),
            ValueRef::Real(x) => Value::Real(x),
            ValueRef::Text(_) => Value::Text(value.as_str()?.to_string()),
            ValueRef::Blob(bytes) => Value::Blob(bytes.to_vec()),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ToSqlOutput<'a> {
    Borrowed(ValueRef<'a>),
    Owned(Value),
}

impl<'a> From<ValueRef<'a>> for ToSqlOutput<'a> {
    fn from(value: ValueRef<'a>) -> ToSqlOutput<'a> {
        ToSqlOutput::Borrowed(value)
    }
}

impl From<Value> for ToSqlOutput<'_> {
    fn from(value: Value) -> Self {
        ToSqlOutput::Owned(value)
    }
}

pub trait ToSql {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>>;
}

macro_rules! to_sql_copy {
    ($($t:ty)*) => {$(
        impl ToSql for $t {
            fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
                Ok(ToSqlOutput::Owned(Value::from(*self)))
            }
        }
    )*};
}

to_sql_copy!(Null bool i8 i16 i32 i64 isize u8 u16 u32 f32 f64);

fn text(of: &[u8]) -> Result<ToSqlOutput<'_>> {
    Ok(ToSqlOutput::Borrowed(ValueRef::Text(of)))
}

fn blob(of: &[u8]) -> Result<ToSqlOutput<'_>> {
    Ok(ToSqlOutput::Borrowed(ValueRef::Blob(of)))
}

// The real crate has `str`, `[u8]` and `&T` for any `T`. A type parameter of Guizo can't be `str` or a slice,
// so those two are written with their `&`.
impl<T: ToSql> ToSql for &T {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        (**self).to_sql()
    }
}

impl ToSql for &str {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        text(self.as_bytes())
    }
}

impl ToSql for String {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        text(self.as_bytes())
    }
}

impl ToSql for Cow<'_, str> {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        text(self.as_bytes())
    }
}

impl ToSql for &[u8] {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        blob(self)
    }
}

impl ToSql for Vec<u8> {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        blob(self)
    }
}

impl<const N: usize> ToSql for [u8; N] {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        blob(&self[..])
    }
}

impl ToSql for Value {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Borrowed(ValueRef::from(self)))
    }
}

impl<T: ToSql> ToSql for Option<T> {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        match self {
            None => Ok(ToSqlOutput::Borrowed(ValueRef::Null)),
            Some(value) => value.to_sql(),
        }
    }
}

impl ToSql for ToSqlOutput<'_> {
    fn to_sql(&self) -> Result<ToSqlOutput<'_>> {
        Ok(match self {
            ToSqlOutput::Borrowed(value) => ToSqlOutput::Borrowed(*value),
            ToSqlOutput::Owned(value) => ToSqlOutput::Borrowed(ValueRef::from(value)),
        })
    }
}
