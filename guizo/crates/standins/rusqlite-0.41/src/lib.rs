// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of `rusqlite` 0.41 that a program uses to open a database and to run statements in it. `rustc` builds
//! the real crate, with SQLite, and this calls it. A query reads all of its rows before it gives the first one,
//! and `query_row` and `exists` read one. Not here: named parameters, savepoints, blobs, functions, hooks, backup,
//! virtual tables, and what the features of the crate add.

use std::fmt;
use std::marker::PhantomData;
use std::ops::{BitOr, Deref};
use std::path::Path;
use std::time::Duration;

use rusqlite_rustc::{Db, SqlValue};

mod error;
pub mod ffi;
mod params;
pub mod types;

pub use crate::error::{Error, Result};
pub use crate::ffi::ErrorCode;
pub use crate::params::{Params, ParamsFromIter, params_from_iter};
pub use crate::types::ToSql;

use crate::error::from_parts;
use crate::types::{FromSql, FromSqlError, ToSqlOutput, Value, ValueRef};

#[macro_export]
macro_rules! params {
    () => {
        &[] as &[&dyn $crate::ToSql]
    };
    ($($param:expr),+ $(,)?) => {
        &[$(&$param as &dyn $crate::ToSql),+] as &[&dyn $crate::ToSql]
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenFlags(i32);

impl OpenFlags {
    pub const SQLITE_OPEN_READ_ONLY: OpenFlags = OpenFlags(0x1);
    pub const SQLITE_OPEN_READ_WRITE: OpenFlags = OpenFlags(0x2);
    pub const SQLITE_OPEN_CREATE: OpenFlags = OpenFlags(0x4);
    pub const SQLITE_OPEN_URI: OpenFlags = OpenFlags(0x40);
    pub const SQLITE_OPEN_MEMORY: OpenFlags = OpenFlags(0x80);
    pub const SQLITE_OPEN_NO_MUTEX: OpenFlags = OpenFlags(0x8000);
    pub const SQLITE_OPEN_FULL_MUTEX: OpenFlags = OpenFlags(0x10000);
    pub const SQLITE_OPEN_SHARED_CACHE: OpenFlags = OpenFlags(0x20000);
    pub const SQLITE_OPEN_PRIVATE_CACHE: OpenFlags = OpenFlags(0x40000);
    pub const SQLITE_OPEN_NOFOLLOW: OpenFlags = OpenFlags(0x1000000);

    pub fn bits(&self) -> i32 {
        self.0
    }
}

impl BitOr for OpenFlags {
    type Output = OpenFlags;

    fn bitor(self, other: OpenFlags) -> OpenFlags {
        OpenFlags(self.0 | other.0)
    }
}

impl Default for OpenFlags {
    fn default() -> OpenFlags {
        // Read, write, create, a name may be a URI, and no mutex.
        OpenFlags(0x2 | 0x4 | 0x40 | 0x8000)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransactionBehavior {
    Deferred,
    Immediate,
    Exclusive,
}

pub struct Connection {
    db: Db,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection").field("path", &rusqlite_rustc::path(&self.db)).finish()
    }
}

fn opened(done: std::result::Result<Db, rusqlite_rustc::SqlError>) -> Result<Connection> {
    match done {
        Ok(db) => Ok(Connection { db }),
        Err(why) => Err(from_parts(why)),
    }
}

impl Connection {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Connection> {
        opened(rusqlite_rustc::open(path.as_ref()))
    }

    pub fn open_with_flags<P: AsRef<Path>>(path: P, flags: OpenFlags) -> Result<Connection> {
        opened(rusqlite_rustc::open_with_flags(path.as_ref(), flags.0))
    }

    pub fn open_in_memory() -> Result<Connection> {
        opened(rusqlite_rustc::open_in_memory())
    }

    fn run(&self, sql: &str, params: params::Bound) -> Result<usize> {
        rusqlite_rustc::execute(&self.db, sql, params.values, params.exact).map_err(from_parts)
    }

    fn find(&self, sql: &str, params: params::Bound, limit: usize) -> Result<rusqlite_rustc::Found> {
        rusqlite_rustc::query(&self.db, sql, params.values, params.exact, limit).map_err(from_parts)
    }

    pub fn execute<P: Params>(&self, sql: &str, params: P) -> Result<usize> {
        // The real crate reports a bad statement before a bad parameter.
        match params.bind() {
            Ok(bound) => self.run(sql, bound),
            Err(why) => {
                self.prepare(sql)?;
                Err(why)
            }
        }
    }

    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        rusqlite_rustc::execute_batch(&self.db, sql).map_err(from_parts)
    }

    pub fn prepare(&self, sql: &str) -> Result<Statement<'_>> {
        let prepared = rusqlite_rustc::prepare(&self.db, sql).map_err(from_parts)?;
        Ok(Statement { conn: self, sql: sql.to_string(), columns: prepared.columns, parameters: prepared.parameters })
    }

    /// Every statement is kept ready on the other side, so this is `prepare`.
    pub fn prepare_cached(&self, sql: &str) -> Result<CachedStatement<'_>> {
        self.prepare(sql)
    }

    pub fn query_row<T, P: Params, F: FnOnce(&Row<'_>) -> Result<T>>(&self, sql: &str, params: P, f: F) -> Result<T> {
        self.prepare(sql)?.query_row(params, f)
    }

    pub fn last_insert_rowid(&self) -> i64 {
        rusqlite_rustc::last_insert_rowid(&self.db)
    }

    pub fn changes(&self) -> u64 {
        rusqlite_rustc::changes(&self.db)
    }

    pub fn total_changes(&self) -> u64 {
        rusqlite_rustc::total_changes(&self.db)
    }

    pub fn is_autocommit(&self) -> bool {
        rusqlite_rustc::is_autocommit(&self.db)
    }

    pub fn busy_timeout(&self, timeout: Duration) -> Result<()> {
        rusqlite_rustc::busy_timeout(&self.db, timeout).map_err(from_parts)
    }

    pub fn pragma_update<V: ToSql>(&self, schema_name: Option<&str>, pragma_name: &str, pragma_value: V) -> Result<()> {
        let value = match pragma_value.to_sql()? {
            ToSqlOutput::Borrowed(value) => value,
            ToSqlOutput::Owned(ref value) => return self.set_pragma(schema_name, pragma_name, ValueRef::from(value)),
        };
        self.set_pragma(schema_name, pragma_name, value)
    }

    fn set_pragma(&self, schema_name: Option<&str>, pragma_name: &str, value: ValueRef<'_>) -> Result<()> {
        let value = params::over(value);
        rusqlite_rustc::pragma_update(&self.db, schema_name, pragma_name, value).map_err(from_parts)
    }

    pub fn pragma_query_value<T, F: FnOnce(&Row<'_>) -> Result<T>>(
        &self,
        schema_name: Option<&str>,
        pragma_name: &str,
        f: F,
    ) -> Result<T> {
        let values = rusqlite_rustc::pragma_query_value(&self.db, schema_name, pragma_name).map_err(from_parts)?;
        let columns = vec![pragma_name.to_string()];
        f(&Row { columns: &columns, values, statement: PhantomData })
    }

    fn begin(&self, behavior: TransactionBehavior) -> Result<Transaction<'_>> {
        self.execute_batch(match behavior {
            TransactionBehavior::Deferred => "BEGIN DEFERRED",
            TransactionBehavior::Immediate => "BEGIN IMMEDIATE",
            TransactionBehavior::Exclusive => "BEGIN EXCLUSIVE",
        })?;
        Ok(Transaction { conn: self })
    }

    pub fn transaction(&mut self) -> Result<Transaction<'_>> {
        self.begin(TransactionBehavior::Deferred)
    }

    pub fn transaction_with_behavior(&mut self, behavior: TransactionBehavior) -> Result<Transaction<'_>> {
        self.begin(behavior)
    }

    pub fn unchecked_transaction(&self) -> Result<Transaction<'_>> {
        self.begin(TransactionBehavior::Deferred)
    }

    pub fn close(self) -> std::result::Result<(), (Connection, Error)> {
        Ok(())
    }
}

pub struct Transaction<'conn> {
    conn: &'conn Connection,
}

impl Transaction<'_> {
    pub fn commit(self) -> Result<()> {
        self.conn.execute_batch("COMMIT")
    }

    pub fn rollback(self) -> Result<()> {
        self.conn.execute_batch("ROLLBACK")
    }
}

impl Deref for Transaction<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.conn
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        // What was not committed is undone.
        if !self.conn.is_autocommit() {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
    }
}

pub struct Statement<'conn> {
    conn: &'conn Connection,
    sql: String,
    columns: Vec<String>,
    parameters: usize,
}

pub type CachedStatement<'conn> = Statement<'conn>;

fn index_of(columns: &[String], name: &str) -> Result<usize> {
    match columns.iter().position(|column| column.eq_ignore_ascii_case(name)) {
        Some(at) => Ok(at),
        None => Err(Error::InvalidColumnName(name.to_string())),
    }
}

impl Statement<'_> {
    pub fn column_names(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator {
        self.columns.iter().map(|name| name.as_str())
    }

    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    pub fn column_name(&self, col: usize) -> Result<&str> {
        match self.columns.get(col) {
            Some(name) => Ok(name),
            None => Err(Error::InvalidColumnIndex(col)),
        }
    }

    pub fn column_index(&self, name: &str) -> Result<usize> {
        index_of(&self.columns, name)
    }

    pub fn parameter_count(&self) -> usize {
        self.parameters
    }

    pub fn execute<P: Params>(&mut self, params: P) -> Result<usize> {
        self.conn.run(&self.sql, params.bind()?)
    }

    pub fn insert<P: Params>(&mut self, params: P) -> Result<i64> {
        match self.execute(params)? {
            1 => Ok(self.conn.last_insert_rowid()),
            changes => Err(Error::StatementChangedRows(changes)),
        }
    }

    fn rows<P: Params>(&mut self, params: P, limit: usize) -> Result<Rows<'_>> {
        let found = self.conn.find(&self.sql, params.bind()?, limit)?;
        // The schema may have changed since the statement was prepared.
        if !found.columns.is_empty() {
            self.columns = found.columns;
        }
        Ok(Rows {
            columns: &self.columns,
            pending: found.rows.into_iter(),
            failure: found.failure.map(from_parts),
            row: None,
        })
    }

    pub fn query<P: Params>(&mut self, params: P) -> Result<Rows<'_>> {
        self.rows(params, 0)
    }

    pub fn query_map<T, P: Params, F: FnMut(&Row<'_>) -> Result<T>>(
        &mut self,
        params: P,
        f: F,
    ) -> Result<MappedRows<'_, F>> {
        Ok(MappedRows { rows: self.rows(params, 0)?, map: f })
    }

    pub fn query_row<T, P: Params, F: FnOnce(&Row<'_>) -> Result<T>>(&mut self, params: P, f: F) -> Result<T> {
        let mut rows = self.rows(params, 1)?;
        match rows.next()? {
            Some(row) => f(row),
            None => Err(Error::QueryReturnedNoRows),
        }
    }

    pub fn exists<P: Params>(&mut self, params: P) -> Result<bool> {
        let mut rows = self.rows(params, 1)?;
        Ok(rows.next()?.is_some())
    }
}

pub struct Rows<'stmt> {
    columns: &'stmt [String],
    pending: std::vec::IntoIter<Vec<SqlValue>>,
    failure: Option<Error>,
    row: Option<Row<'stmt>>,
}

impl<'stmt> Rows<'stmt> {
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<&Row<'stmt>>> {
        self.row = match self.pending.next() {
            Some(values) => Some(Row { columns: self.columns, values, statement: PhantomData }),
            None => match self.failure.take() {
                Some(why) => return Err(why),
                None => None,
            },
        };
        Ok(self.row.as_ref())
    }

    pub fn mapped<T, F: FnMut(&Row<'_>) -> Result<T>>(self, f: F) -> MappedRows<'stmt, F> {
        MappedRows { rows: self, map: f }
    }
}

pub struct MappedRows<'stmt, F> {
    rows: Rows<'stmt>,
    map: F,
}

impl<T, F: FnMut(&Row<'_>) -> Result<T>> Iterator for MappedRows<'_, F> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Result<T>> {
        match self.rows.next() {
            Ok(Some(row)) => Some((self.map)(row)),
            Ok(None) => None,
            Err(why) => Some(Err(why)),
        }
    }
}

pub struct Row<'stmt> {
    columns: &'stmt [String],
    values: Vec<SqlValue>,
    statement: PhantomData<&'stmt ()>,
}

pub trait RowIndex {
    fn idx(&self, columns: &[String]) -> Result<usize>;
}

impl RowIndex for usize {
    fn idx(&self, columns: &[String]) -> Result<usize> {
        if *self >= columns.len() {
            return Err(Error::InvalidColumnIndex(*self));
        }
        Ok(*self)
    }
}

impl RowIndex for &str {
    fn idx(&self, columns: &[String]) -> Result<usize> {
        index_of(columns, self)
    }
}

impl Row<'_> {
    pub fn get_ref<I: RowIndex>(&self, idx: I) -> Result<ValueRef<'_>> {
        let at = idx.idx(self.columns)?;
        Ok(match &self.values[at] {
            SqlValue::Null => ValueRef::Null,
            SqlValue::Integer(n) => ValueRef::Integer(*n),
            SqlValue::Real(x) => ValueRef::Real(*x),
            SqlValue::Text(text) => ValueRef::Text(text),
            SqlValue::Blob(bytes) => ValueRef::Blob(bytes),
        })
    }

    pub fn get<I: RowIndex, T: FromSql>(&self, idx: I) -> Result<T> {
        let at = idx.idx(self.columns)?;
        let value = self.get_ref(at)?;
        T::column_result(value).map_err(|why| match why {
            FromSqlError::InvalidType => {
                Error::InvalidColumnType(at, self.columns[at].clone(), value.data_type())
            }
            FromSqlError::OutOfRange(n) => Error::IntegralValueOutOfRange(at, n),
            FromSqlError::Utf8Error(why) => Error::Utf8Error(at, why),
            FromSqlError::Other(why) => Error::FromSqlConversionFailure(at, value.data_type(), why),
            FromSqlError::InvalidBlobSize { .. } => {
                Error::FromSqlConversionFailure(at, value.data_type(), Box::new(why))
            }
        })
    }
}

pub trait OptionalExtension<T> {
    fn optional(self) -> Result<Option<T>>;
}

impl<T> OptionalExtension<T> for Result<T> {
    fn optional(self) -> Result<Option<T>> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(Error::QueryReturnedNoRows) => Ok(None),
            Err(why) => Err(why),
        }
    }
}
