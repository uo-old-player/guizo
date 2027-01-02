// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! `Error` with the variants and the messages of `rusqlite` 0.41.

use std::error;
use std::ffi::{CString, NulError};
use std::fmt;
use std::path::PathBuf;
use std::str::Utf8Error;

use rusqlite_rustc::SqlError;

use crate::ffi;
use crate::types::{FromSqlError, Type};

pub type Result<T, E = Error> = std::result::Result<T, E>;

const UNKNOWN_COLUMN: usize = usize::MAX;

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    SqliteFailure(ffi::Error, Option<String>),
    SqliteSingleThreadedMode,
    FromSqlConversionFailure(usize, Type, Box<dyn error::Error + Send + Sync + 'static>),
    IntegralValueOutOfRange(usize, i64),
    Utf8Error(usize, Utf8Error),
    NulError(NulError),
    InvalidParameterName(String),
    InvalidPath(PathBuf),
    ExecuteReturnedResults,
    QueryReturnedNoRows,
    QueryReturnedMoreThanOneRow,
    InvalidColumnIndex(usize),
    InvalidColumnName(String),
    InvalidColumnType(usize, String, Type),
    StatementChangedRows(usize),
    ToSqlConversionFailure(Box<dyn error::Error + Send + Sync + 'static>),
    InvalidQuery,
    MultipleStatement,
    InvalidParameterCount(usize, usize),
    SqlInputError { error: ffi::Error, msg: String, sql: String, offset: std::ffi::c_int },
}

pub(crate) fn from_parts(why: SqlError) -> Error {
    match why.kind {
        1 => Error::SqlInputError {
            error: ffi::Error::new(why.code),
            msg: why.message.unwrap_or_default(),
            sql: why.sql,
            offset: why.first as std::ffi::c_int,
        },
        2 => Error::InvalidParameterCount(why.first, why.second),
        3 => Error::ExecuteReturnedResults,
        4 => Error::MultipleStatement,
        5 => {
            let mut text = vec![b'.'; why.first];
            text.push(0);
            Error::NulError(CString::new(text).unwrap_err())
        }
        6 => Error::InvalidParameterName(why.message.unwrap_or_default()),
        _ => Error::SqliteFailure(ffi::Error::new(why.code), why.message),
    }
}

impl Error {
    pub fn sqlite_error(&self) -> Option<&ffi::Error> {
        match self {
            Error::SqliteFailure(error, _) => Some(error),
            _ => None,
        }
    }

    pub fn sqlite_error_code(&self) -> Option<ffi::ErrorCode> {
        self.sqlite_error().map(|error| error.code)
    }
}

impl PartialEq for Error {
    fn eq(&self, other: &Error) -> bool {
        match (self, other) {
            (Error::SqliteFailure(a, b), Error::SqliteFailure(c, d)) => a == c && b == d,
            (Error::QueryReturnedNoRows, Error::QueryReturnedNoRows) => true,
            (Error::ExecuteReturnedResults, Error::ExecuteReturnedResults) => true,
            (Error::MultipleStatement, Error::MultipleStatement) => true,
            (Error::InvalidColumnIndex(a), Error::InvalidColumnIndex(b)) => a == b,
            (Error::InvalidColumnName(a), Error::InvalidColumnName(b)) => a == b,
            (Error::InvalidColumnType(a, b, c), Error::InvalidColumnType(d, e, f)) => a == d && b == e && c == f,
            (Error::IntegralValueOutOfRange(a, b), Error::IntegralValueOutOfRange(c, d)) => a == c && b == d,
            (Error::InvalidParameterCount(a, b), Error::InvalidParameterCount(c, d)) => a == c && b == d,
            (Error::StatementChangedRows(a), Error::StatementChangedRows(b)) => a == b,
            (Error::Utf8Error(a, b), Error::Utf8Error(c, d)) => a == c && b == d,
            (Error::NulError(a), Error::NulError(b)) => a == b,
            (Error::InvalidParameterName(a), Error::InvalidParameterName(b)) => a == b,
            (Error::InvalidPath(a), Error::InvalidPath(b)) => a == b,
            (Error::SqliteSingleThreadedMode, Error::SqliteSingleThreadedMode) => true,
            (Error::QueryReturnedMoreThanOneRow, Error::QueryReturnedMoreThanOneRow) => true,
            (Error::InvalidQuery, Error::InvalidQuery) => true,
            (
                Error::SqlInputError { error: a, msg: b, sql: c, offset: d },
                Error::SqlInputError { error: e, msg: f, sql: g, offset: h },
            ) => a == e && b == f && c == g && d == h,
            _ => false,
        }
    }
}

impl From<Utf8Error> for Error {
    fn from(why: Utf8Error) -> Error {
        Error::Utf8Error(UNKNOWN_COLUMN, why)
    }
}

impl From<NulError> for Error {
    fn from(why: NulError) -> Error {
        Error::NulError(why)
    }
}

impl From<FromSqlError> for Error {
    fn from(why: FromSqlError) -> Error {
        match why {
            FromSqlError::OutOfRange(value) => Error::IntegralValueOutOfRange(UNKNOWN_COLUMN, value),
            FromSqlError::InvalidBlobSize { .. } => {
                Error::FromSqlConversionFailure(UNKNOWN_COLUMN, Type::Blob, Box::new(why))
            }
            FromSqlError::Other(source) => Error::FromSqlConversionFailure(UNKNOWN_COLUMN, Type::Null, source),
            _ => Error::FromSqlConversionFailure(UNKNOWN_COLUMN, Type::Null, Box::new(why)),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::SqliteFailure(error, None) => fmt::Display::fmt(error, f),
            Error::SqliteFailure(_, Some(message)) => write!(f, "{message}"),
            Error::SqliteSingleThreadedMode => {
                write!(f, "SQLite was compiled or configured for single-threaded use only")
            }
            Error::FromSqlConversionFailure(at, kind, why) => {
                if *at == UNKNOWN_COLUMN {
                    fmt::Display::fmt(why, f)
                } else {
                    write!(f, "Conversion error from type {kind} at index: {at}, {why}")
                }
            }
            Error::IntegralValueOutOfRange(at, value) => {
                if *at == UNKNOWN_COLUMN {
                    write!(f, "Integer {value} out of range")
                } else {
                    write!(f, "Integer {value} out of range at index {at}")
                }
            }
            Error::Utf8Error(at, why) => {
                if *at == UNKNOWN_COLUMN {
                    fmt::Display::fmt(why, f)
                } else {
                    write!(f, "{why} at index {at}")
                }
            }
            Error::NulError(why) => fmt::Display::fmt(why, f),
            Error::InvalidParameterName(name) => write!(f, "Invalid parameter name: {name}"),
            Error::InvalidPath(path) => write!(f, "Invalid path: {}", path.to_string_lossy()),
            Error::ExecuteReturnedResults => write!(f, "Execute returned results - did you mean to call query?"),
            Error::QueryReturnedNoRows => write!(f, "Query returned no rows"),
            Error::QueryReturnedMoreThanOneRow => write!(f, "Query returned more than one row"),
            Error::InvalidColumnIndex(at) => write!(f, "Invalid column index: {at}"),
            Error::InvalidColumnName(name) => write!(f, "Invalid column name: {name}"),
            Error::InvalidColumnType(at, name, kind) => {
                write!(f, "Invalid column type {kind} at index: {at}, name: {name}")
            }
            Error::InvalidParameterCount(given, wanted) => {
                write!(f, "Wrong number of parameters passed to query. Got {given}, needed {wanted}")
            }
            Error::StatementChangedRows(count) => write!(f, "Query changed {count} rows"),
            Error::ToSqlConversionFailure(why) => fmt::Display::fmt(why, f),
            Error::InvalidQuery => write!(f, "Query is not read-only"),
            Error::MultipleStatement => write!(f, "Multiple statements provided"),
            Error::SqlInputError { msg, sql, offset, .. } => write!(f, "{msg} in {sql} at offset {offset}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Error::SqliteFailure(error, _) => Some(error),
            Error::Utf8Error(_, why) => Some(why),
            Error::NulError(why) => Some(why),
            Error::FromSqlConversionFailure(_, _, why) => Some(&**why),
            Error::ToSqlConversionFailure(why) => Some(&**why),
            Error::SqlInputError { error, .. } => Some(error),
            _ => None,
        }
    }
}
