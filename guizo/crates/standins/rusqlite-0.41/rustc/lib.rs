// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What the front of `rusqlite` calls. A value goes over as `SqlValue`, and a row as a list of them.

use std::path::Path;
use std::time::Duration;

use rusqlite::types::{Value, ValueRef};
use rusqlite::{CachedStatement, Connection, OpenFlags, params_from_iter};

pub struct Db {
    inner: Connection,
}

pub enum SqlValue {
    Null,
    Integer(i64),
    Real(f64),
    Text(Vec<u8>),
    Blob(Vec<u8>),
}

/// An error of the real crate, in parts. `kind` says which one, and the front builds it again.
pub struct SqlError {
    pub kind: u32,
    pub code: i32,
    pub message: Option<String>,
    pub sql: String,
    pub first: usize,
    pub second: usize,
}

pub struct Prepared {
    pub columns: Vec<String>,
    pub parameters: usize,
}

pub struct Found {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<SqlValue>>,
    /// What stopped the query after those rows.
    pub failure: Option<SqlError>,
}

fn told(why: rusqlite::Error) -> SqlError {
    let mut told = SqlError { kind: 0, code: 1, message: None, sql: String::new(), first: 0, second: 0 };
    match why {
        rusqlite::Error::SqliteFailure(error, message) => {
            told.code = error.extended_code;
            told.message = message;
        }
        rusqlite::Error::SqlInputError { error, msg, sql, offset } => {
            told.kind = 1;
            told.code = error.extended_code;
            told.message = Some(msg);
            told.sql = sql;
            told.first = offset as usize;
        }
        rusqlite::Error::InvalidParameterCount(given, wanted) => {
            told.kind = 2;
            told.first = given;
            told.second = wanted;
        }
        rusqlite::Error::ExecuteReturnedResults => told.kind = 3,
        rusqlite::Error::MultipleStatement => told.kind = 4,
        rusqlite::Error::NulError(why) => {
            told.kind = 5;
            told.first = why.nul_position();
        }
        rusqlite::Error::InvalidParameterName(name) => {
            told.kind = 6;
            told.message = Some(name);
        }
        other => told.message = Some(other.to_string()),
    }
    told
}

fn value(one: SqlValue) -> Value {
    match one {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(n) => Value::Integer(n),
        SqlValue::Real(x) => Value::Real(x),
        // The front takes text from a `String` or a `&str`, so it is UTF-8.
        SqlValue::Text(text) => Value::Text(String::from_utf8_lossy(&text).into_owned()),
        SqlValue::Blob(bytes) => Value::Blob(bytes),
    }
}

fn kept(one: ValueRef<'_>) -> SqlValue {
    match one {
        ValueRef::Null => SqlValue::Null,
        ValueRef::Integer(n) => SqlValue::Integer(n),
        ValueRef::Real(x) => SqlValue::Real(x),
        ValueRef::Text(text) => SqlValue::Text(text.to_vec()),
        ValueRef::Blob(bytes) => SqlValue::Blob(bytes.to_vec()),
    }
}

fn whole(row: &rusqlite::Row<'_>) -> Vec<SqlValue> {
    (0..row.as_ref().column_count()).map(|at| row.get_ref(at).map_or(SqlValue::Null, kept)).collect()
}

fn opened(done: rusqlite::Result<Connection>) -> Result<Db, SqlError> {
    done.map(|inner| Db { inner }).map_err(told)
}

pub fn open(path: &Path) -> Result<Db, SqlError> {
    opened(Connection::open(path))
}

pub fn open_with_flags(path: &Path, flags: i32) -> Result<Db, SqlError> {
    opened(Connection::open_with_flags(path, OpenFlags::from_bits_retain(flags)))
}

pub fn open_in_memory() -> Result<Db, SqlError> {
    opened(Connection::open_in_memory())
}

fn statement<'a>(db: &'a Db, sql: &str) -> Result<CachedStatement<'a>, SqlError> {
    db.inner.prepare_cached(sql).map_err(|why| {
        // The cache trims the text, which the error of a bad one shows. Ask again without it.
        told(db.inner.prepare(sql).err().unwrap_or(why))
    })
}

/// The statement, after the check that a tuple or an array of parameters has before it is bound.
fn ready<'a>(db: &'a Db, sql: &str, given: usize, exact: bool) -> Result<CachedStatement<'a>, SqlError> {
    let statement = statement(db, sql)?;
    if exact && given != statement.parameter_count() {
        return Err(told(rusqlite::Error::InvalidParameterCount(given, statement.parameter_count())));
    }
    Ok(statement)
}

fn names(statement: &rusqlite::Statement<'_>) -> Vec<String> {
    statement.column_names().into_iter().map(String::from).collect()
}

pub fn prepare(db: &Db, sql: &str) -> Result<Prepared, SqlError> {
    let statement = statement(db, sql)?;
    Ok(Prepared { columns: names(&statement), parameters: statement.parameter_count() })
}

pub fn execute(db: &Db, sql: &str, params: Vec<SqlValue>, exact: bool) -> Result<usize, SqlError> {
    let mut statement = ready(db, sql, params.len(), exact)?;
    statement.execute(params_from_iter(params.into_iter().map(value))).map_err(told)
}

/// The rows of a query: all of them, or no more than `limit` if it is not zero.
pub fn query(db: &Db, sql: &str, params: Vec<SqlValue>, exact: bool, limit: usize) -> Result<Found, SqlError> {
    let mut statement = ready(db, sql, params.len(), exact)?;
    let mut rows = statement.query(params_from_iter(params.into_iter().map(value))).map_err(told)?;
    let mut found = Found { columns: Vec::new(), rows: Vec::new(), failure: None };
    loop {
        match rows.next() {
            Ok(Some(row)) => {
                if found.rows.is_empty() {
                    found.columns = names(row.as_ref());
                }
                found.rows.push(whole(row));
            }
            Ok(None) => break,
            Err(why) => {
                found.failure = Some(told(why));
                break;
            }
        }
        if found.rows.len() == limit {
            break;
        }
    }
    Ok(found)
}

pub fn execute_batch(db: &Db, sql: &str) -> Result<(), SqlError> {
    db.inner.execute_batch(sql).map_err(told)
}

pub fn pragma_update(db: &Db, schema: Option<&str>, name: &str, to: SqlValue) -> Result<(), SqlError> {
    db.inner.pragma_update(schema, name, value(to)).map_err(told)
}

pub fn pragma_query_value(db: &Db, schema: Option<&str>, name: &str) -> Result<Vec<SqlValue>, SqlError> {
    db.inner.pragma_query_value(schema, name, |row| Ok(whole(row))).map_err(told)
}

pub fn busy_timeout(db: &Db, wait: Duration) -> Result<(), SqlError> {
    db.inner.busy_timeout(wait).map_err(told)
}

pub fn last_insert_rowid(db: &Db) -> i64 {
    db.inner.last_insert_rowid()
}

pub fn changes(db: &Db) -> u64 {
    db.inner.changes()
}

pub fn total_changes(db: &Db) -> u64 {
    db.inner.total_changes()
}

pub fn is_autocommit(db: &Db) -> bool {
    db.inner.is_autocommit()
}

pub fn path(db: &Db) -> Option<String> {
    db.inner.path().map(String::from)
}

pub fn code_text(code: i32) -> String {
    rusqlite::ffi::code_to_str(code).to_string()
}
