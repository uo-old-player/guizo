// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What can be given as the parameters of a statement.

use rusqlite_rustc::SqlValue;

use crate::Result;
use crate::types::{ToSql, ToSqlOutput, ValueRef};

/// The values, in order. `exact` is for tuples, whose count is checked before anything is bound.
pub struct Bound {
    pub(crate) values: Vec<SqlValue>,
    pub(crate) exact: bool,
}

pub trait Params {
    fn bind(self) -> Result<Bound>;
}

pub(crate) fn over(value: ValueRef<'_>) -> SqlValue {
    match value {
        ValueRef::Null => SqlValue::Null,
        ValueRef::Integer(n) => SqlValue::Integer(n),
        ValueRef::Real(x) => SqlValue::Real(x),
        ValueRef::Text(text) => SqlValue::Text(text.to_vec()),
        ValueRef::Blob(bytes) => SqlValue::Blob(bytes.to_vec()),
    }
}

fn push_output(values: &mut Vec<SqlValue>, output: ToSqlOutput<'_>) {
    values.push(match &output {
        ToSqlOutput::Borrowed(value) => over(*value),
        ToSqlOutput::Owned(value) => over(ValueRef::from(value)),
    });
}

fn push<T: ToSql>(values: &mut Vec<SqlValue>, one: &T) -> Result<()> {
    push_output(values, one.to_sql()?);
    Ok(())
}

fn all<T: ToSql>(list: &[T]) -> Result<Bound> {
    let mut values = Vec::with_capacity(list.len());
    for one in list {
        push(&mut values, one)?;
    }
    Ok(Bound { values, exact: false })
}

impl Params for &[&dyn ToSql] {
    fn bind(self) -> Result<Bound> {
        let mut values = Vec::with_capacity(self.len());
        for one in self {
            push_output(&mut values, one.to_sql()?);
        }
        Ok(Bound { values, exact: false })
    }
}

impl Params for [&dyn ToSql; 0] {
    fn bind(self) -> Result<Bound> {
        Ok(Bound { values: Vec::new(), exact: true })
    }
}

impl Params for () {
    fn bind(self) -> Result<Bound> {
        Ok(Bound { values: Vec::new(), exact: true })
    }
}

macro_rules! arrays {
    ($($n:literal)*) => {$(
        impl<T: ToSql> Params for [T; $n] {
            fn bind(self) -> Result<Bound> {
                all(&self)
            }
        }

        impl<T: ToSql> Params for &[T; $n] {
            fn bind(self) -> Result<Bound> {
                all(self)
            }
        }
    )*};
}

arrays!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);

macro_rules! tuples {
    ($(($($t:ident $at:tt)+))*) => {$(
        impl<$($t: ToSql),+> Params for ($($t,)+) {
            fn bind(self) -> Result<Bound> {
                let mut values = Vec::new();
                $(push(&mut values, &self.$at)?;)+
                Ok(Bound { values, exact: true })
            }
        }
    )*};
}

tuples! {
    (A 0)
    (A 0 B 1)
    (A 0 B 1 C 2)
    (A 0 B 1 C 2 D 3)
    (A 0 B 1 C 2 D 3 E 4)
    (A 0 B 1 C 2 D 3 E 4 F 5)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9 K 10)
    (A 0 B 1 C 2 D 3 E 4 F 5 G 6 H 7 I 8 J 9 K 10 L 11)
}

#[derive(Clone, Debug)]
pub struct ParamsFromIter<I>(I);

pub fn params_from_iter<I: IntoIterator>(iter: I) -> ParamsFromIter<I>
where
    I::Item: ToSql,
{
    ParamsFromIter(iter)
}

impl<I: IntoIterator> Params for ParamsFromIter<I>
where
    I::Item: ToSql,
{
    fn bind(self) -> Result<Bound> {
        let mut values = Vec::new();
        for one in self.0 {
            push(&mut values, &one)?;
        }
        Ok(Bound { values, exact: false })
    }
}
