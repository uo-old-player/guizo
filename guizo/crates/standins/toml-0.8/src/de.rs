// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Text of TOML into the types of a program. The steps and the messages are those of `toml_edit`.

use std::fmt;
use std::marker::PhantomData;
use std::ops::Range;

use serde::de::value::BorrowedStrDeserializer;
use serde::de::{self, DeserializeSeed, IntoDeserializer, Visitor};
use toml_rustc::{Item, Key, Node};

pub fn from_str<T>(s: &str) -> Result<T, Error>
where
    T: de::DeserializeOwned,
{
    T::deserialize(Deserializer::new(s))
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TomlError {
    message: String,
    raw: Option<String>,
    keys: Vec<String>,
    span: Option<Range<usize>>,
}

#[derive(PartialEq, Eq, Clone)]
pub struct Error {
    inner: TomlError,
}

impl Error {
    fn at(message: String, span: Option<Range<usize>>) -> Self {
        Error { inner: TomlError { message, raw: None, keys: Vec::new(), span } }
    }

    fn placed(mut self, span: Option<Range<usize>>) -> Self {
        if self.inner.span.is_none() {
            self.inner.span = span;
        }
        self
    }

    pub(crate) fn add_key(&mut self, key: String) {
        self.inner.keys.insert(0, key);
    }

    pub fn message(&self) -> &str {
        &self.inner.message
    }

    pub fn span(&self) -> Option<Range<usize>> {
        self.inner.span.clone()
    }
}

impl de::Error for Error {
    fn custom<T>(msg: T) -> Self
    where
        T: fmt::Display,
    {
        Error::at(msg.to_string(), None)
    }
}

/// The line and the column of a place, both from zero.
fn position(input: &[u8], index: usize) -> (usize, usize) {
    if input.is_empty() {
        return (0, index);
    }
    let safe = index.min(input.len() - 1);
    let past = index - safe;
    let start = input[..safe].iter().rposition(|b| *b == b'\n').map_or(0, |at| at + 1);
    let line = input[..start].iter().filter(|b| **b == b'\n').count();
    let column = std::str::from_utf8(&input[start..=safe]).map_or(safe - start, |s| s.chars().count() - 1);
    (line, column + past)
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut context = false;
        if let (Some(raw), Some(span)) = (&self.inner.raw, self.span()) {
            context = true;
            let (line, column) = position(raw.as_bytes(), span.start);
            let number = line + 1;
            let gutter = number.to_string().len();
            let content = raw.split('\n').nth(line).expect("valid line number");
            let width = (span.end - span.start).min(content.len().saturating_sub(column));
            writeln!(f, "TOML parse error at line {}, column {}", number, column + 1)?;
            for _ in 0..=gutter {
                write!(f, " ")?;
            }
            writeln!(f, "|")?;
            write!(f, "{number} | ")?;
            writeln!(f, "{content}")?;
            for _ in 0..=gutter {
                write!(f, " ")?;
            }
            write!(f, "|")?;
            for _ in 0..=column {
                write!(f, " ")?;
            }
            write!(f, "^")?;
            for _ in 1..width {
                write!(f, "^")?;
            }
            writeln!(f)?;
        }
        writeln!(f, "{}", self.inner.message)?;
        if !context && !self.inner.keys.is_empty() {
            writeln!(f, "in `{}`", self.inner.keys.join("."))?;
        }
        Ok(())
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.inner, f)
    }
}

impl std::error::Error for Error {}

fn range(span: Option<(usize, usize)>) -> Option<Range<usize>> {
    span.map(|(start, end)| start..end)
}

fn read(parsed: Result<Node, toml_rustc::Refused>) -> Result<Node, Error> {
    parsed.map_err(|why| Error::at(why.message, range(why.span)))
}

/// A whole document.
pub struct Deserializer<'a> {
    input: &'a str,
}

impl<'a> Deserializer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input }
    }

    /// Reads the text, goes over its tree with `walk`, and gives the text to an error, to show the place.
    fn run<T>(self, walk: impl FnOnce(Tree) -> Result<T, Error>) -> Result<T, Error> {
        read(toml_rustc::document(self.input)).and_then(|node| walk(Tree::new(node))).map_err(|mut error| {
            error.inner.raw = Some(self.input.to_string());
            error
        })
    }
}

/// One value, as after the `=` of a line.
pub struct ValueDeserializer<'a> {
    input: &'a str,
}

impl<'a> ValueDeserializer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self { input }
    }

    fn run<T>(self, walk: impl FnOnce(Tree) -> Result<T, Error>) -> Result<T, Error> {
        let mut node = read(toml_rustc::single(self.input)).map_err(|mut error| {
            error.inner.raw = Some(self.input.to_string());
            error
        })?;
        forget(&mut node);
        walk(Tree::new(node))
    }
}

/// `toml_edit` keeps no places in a value that was parsed by itself.
fn forget(node: &mut Node) {
    node.span = None;
    match &mut node.item {
        Item::Array(all) => {
            for one in all.iter_mut() {
                forget(one);
            }
        }
        Item::Table(all) => {
            for (key, value) in all.iter_mut() {
                key.span = None;
                forget(value);
            }
        }
        _ => {}
    }
}

macro_rules! of_text {
    ($name:ident) => {
        impl<'de> de::Deserializer<'de> for $name<'_> {
            type Error = Error;

            fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                self.run(|tree| tree.deserialize_any(visitor))
            }

            fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
                self.run(|tree| tree.deserialize_option(visitor))
            }

            fn deserialize_newtype_struct<V: Visitor<'de>>(
                self,
                name: &'static str,
                visitor: V,
            ) -> Result<V::Value, Error> {
                self.run(|tree| tree.deserialize_newtype_struct(name, visitor))
            }

            fn deserialize_struct<V: Visitor<'de>>(
                self,
                name: &'static str,
                fields: &'static [&'static str],
                visitor: V,
            ) -> Result<V::Value, Error> {
                self.run(|tree| tree.deserialize_struct(name, fields, visitor))
            }

            fn deserialize_enum<V: Visitor<'de>>(
                self,
                name: &'static str,
                variants: &'static [&'static str],
                visitor: V,
            ) -> Result<V::Value, Error> {
                self.run(|tree| tree.deserialize_enum(name, variants, visitor))
            }

            serde::forward_to_deserialize_any! {
                bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string seq bytes byte_buf map unit ignored_any
                unit_struct tuple_struct tuple identifier
            }
        }
    };
}

of_text!(Deserializer);
of_text!(ValueDeserializer);

/// A node of the tree that was read.
struct Tree {
    node: Node,
    /// Whether a table may have only the fields of the struct.
    strict: bool,
}

impl Tree {
    fn new(node: Node) -> Self {
        Tree { node, strict: false }
    }

    fn span(&self) -> Option<Range<usize>> {
        range(self.node.span)
    }
}

impl<'de> de::Deserializer<'de> for Tree {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let span = self.span();
        match self.node.item {
            Item::Text(text) => visitor.visit_string(text),
            Item::Integer(number) => visitor.visit_i64(number),
            Item::Float(number) => visitor.visit_f64(number),
            Item::Boolean(truth) => visitor.visit_bool(truth),
            Item::Datetime(when) => visitor.visit_map(When { date: Some(when) }),
            Item::Array(all) => visitor.visit_seq(Elements { rest: all.into_iter() }),
            Item::Table(all) => visitor.visit_map(Entries::new(all, span.clone())),
        }
        .map_err(|error: Error| error.placed(span))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let span = self.span();
        visitor.visit_some(self).map_err(|error: Error| error.placed(span))
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _name: &'static str, visitor: V) -> Result<V::Value, Error> {
        let span = self.span();
        visitor.visit_newtype_struct(self).map_err(|error: Error| error.placed(span))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let span = self.span();
        if serde_spanned::__unstable::is_spanned(name, fields) {
            if let Some(span) = span.clone() {
                return visitor.visit_map(Placed::new(self, span));
            }
        }
        if name == toml_datetime::__unstable::NAME && fields == [toml_datetime::__unstable::FIELD] {
            if let Item::Datetime(when) = &self.node.item {
                let map = When { date: Some(when.clone()) };
                return visitor.visit_map(map).map_err(|error: Error| error.placed(span));
            }
        }
        if self.strict {
            if let Item::Table(all) = &self.node.item {
                only(all, fields).map_err(|error| error.placed(span))?;
            }
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let span = self.span();
        match self.node.item {
            Item::Text(text) => visitor.visit_enum(text.into_deserializer()),
            Item::Table(all) if all.is_empty() => {
                Err(Error::at("wanted exactly 1 element, found 0 elements".to_string(), span.clone()))
            }
            Item::Table(all) if all.len() != 1 => {
                Err(Error::at("wanted exactly 1 element, more than 1 element".to_string(), span.clone()))
            }
            Item::Table(all) => visitor.visit_enum(Entries::new(all, span.clone())),
            _ => Err(Error::at("wanted string or table".to_string(), span.clone())),
        }
        .map_err(|error: Error| error.placed(span))
    }

    serde::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string seq bytes byte_buf map unit ignored_any unit_struct
        tuple_struct tuple identifier
    }
}

impl IntoDeserializer<'_, Error> for Tree {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

fn only(all: &[(Key, Node)], fields: &'static [&'static str]) -> Result<(), Error> {
    let extra: Vec<&Key> = all.iter().map(|(key, _)| key).filter(|key| !fields.contains(&key.name.as_str())).collect();
    if extra.is_empty() {
        return Ok(());
    }
    let names: Vec<&str> = extra.iter().map(|key| key.name.as_str()).collect();
    let message = format!(
        "unexpected keys in table: {}, available keys: {}",
        names.join(", "),
        fields.join(", "),
    );
    Err(Error::at(message, range(extra[0].span)))
}

struct Elements {
    rest: std::vec::IntoIter<Node>,
}

impl<'de> de::SeqAccess<'de> for Elements {
    type Error = Error;

    fn next_element_seed<T: DeserializeSeed<'de>>(&mut self, seed: T) -> Result<Option<T::Value>, Error> {
        match self.rest.next() {
            Some(node) => seed.deserialize(Tree::new(node)).map(Some),
            None => Ok(None),
        }
    }
}

struct Entries {
    rest: std::vec::IntoIter<(Key, Node)>,
    span: Option<Range<usize>>,
    value: Option<(Key, Node)>,
}

impl Entries {
    fn new(all: Vec<(Key, Node)>, span: Option<Range<usize>>) -> Self {
        Entries { rest: all.into_iter(), span, value: None }
    }
}

impl<'de> de::MapAccess<'de> for Entries {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Error> {
        let Some((key, node)) = self.rest.next() else {
            return Ok(None);
        };
        let span = range(key.span);
        let name = Name { name: key.name.clone(), span: span.clone() };
        let found = seed.deserialize(name).map(Some).map_err(|error: Error| error.placed(span));
        self.value = Some((key, node));
        found
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Error> {
        let (key, node) = self.value.take().expect("no more values in next_value_seed");
        let span = range(node.span).or_else(|| range(key.span));
        seed.deserialize(Tree::new(node)).map_err(|error: Error| {
            let mut error = error.placed(span);
            error.add_key(key.name);
            error
        })
    }
}

impl<'de> de::EnumAccess<'de> for Entries {
    type Error = Error;
    type Variant = Variant;

    fn variant_seed<V: DeserializeSeed<'de>>(mut self, seed: V) -> Result<(V::Value, Variant), Error> {
        let Some((key, node)) = self.rest.next() else {
            let message = "expected table with exactly 1 entry, found empty table".to_string();
            return Err(Error::at(message, self.span));
        };
        let span = range(key.span);
        let name = seed.deserialize(key.name.into_deserializer()).map_err(|error: Error| error.placed(span))?;
        Ok((name, Variant { node }))
    }
}

/// The content of a variant that is written as a table of one entry.
struct Variant {
    node: Node,
}

impl Variant {
    /// The elements of a tuple, from an array or from a table whose keys count from zero.
    fn tuple(self, len: usize) -> Result<(Vec<Node>, Option<Range<usize>>), Error> {
        let span = range(self.node.span);
        let all = match self.node.item {
            Item::Array(all) => all,
            Item::Table(entries) => {
                let mut all = Vec::new();
                for (index, (key, value)) in entries.into_iter().enumerate() {
                    if key.name.parse::<usize>() != Ok(index) {
                        let message = format!("expected table key `{}`, but was `{}`", index, key.name);
                        return Err(Error::at(message, range(key.span)));
                    }
                    all.push(value);
                }
                all
            }
            other => return Err(Error::at(format!("expected table, found {}", type_name(&other)), span)),
        };
        if all.len() != len {
            return Err(Error::at(format!("expected tuple with length {len}"), span));
        }
        Ok((all, span))
    }
}

fn type_name(item: &Item) -> &'static str {
    match item {
        Item::Text(_) => "string",
        Item::Integer(_) => "integer",
        Item::Float(_) => "float",
        Item::Boolean(_) => "boolean",
        Item::Datetime(_) => "datetime",
        Item::Array(_) => "array",
        Item::Table(_) => "table",
    }
}

impl<'de> de::VariantAccess<'de> for Variant {
    type Error = Error;

    fn unit_variant(self) -> Result<(), Error> {
        let span = range(self.node.span);
        match &self.node.item {
            Item::Array(all) if all.is_empty() => Ok(()),
            Item::Table(all) if all.is_empty() => Ok(()),
            Item::Array(_) | Item::Table(_) => Err(Error::at("expected empty table".to_string(), span)),
            other => Err(Error::at(format!("expected table, found {}", type_name(other)), span)),
        }
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, Error> {
        seed.deserialize(Tree::new(self.node))
    }

    fn tuple_variant<V: Visitor<'de>>(self, len: usize, visitor: V) -> Result<V::Value, Error> {
        let (all, span) = self.tuple(len)?;
        visitor.visit_seq(Elements { rest: all.into_iter() }).map_err(|error: Error| error.placed(span))
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        let tree = Tree { node: self.node, strict: true };
        de::Deserializer::deserialize_struct(tree, "", fields, visitor)
    }
}

/// A key of a table.
struct Name {
    name: String,
    span: Option<Range<usize>>,
}

impl IntoDeserializer<'_, Error> for Name {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> de::Deserializer<'de> for Name {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(self.name)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_enum(self)
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        name: &'static str,
        fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        if serde_spanned::__unstable::is_spanned(name, fields) {
            if let Some(span) = self.span.clone() {
                return visitor.visit_map(Placed::new(Word(self.name), span));
            }
        }
        self.deserialize_any(visitor)
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(self, _name: &'static str, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }

    serde::forward_to_deserialize_any! {
        bool u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 char str string seq bytes byte_buf map option unit ignored_any
        unit_struct tuple_struct tuple identifier
    }
}

struct Word(String);

impl<'de> IntoDeserializer<'de, Error> for Word {
    type Deserializer = serde::de::value::StringDeserializer<Error>;

    fn into_deserializer(self) -> Self::Deserializer {
        self.0.into_deserializer()
    }
}

impl<'de> de::EnumAccess<'de> for Name {
    type Error = Error;
    type Variant = UnitOnly<Error>;

    fn variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<(T::Value, UnitOnly<Error>), Error> {
        seed.deserialize(self).map(|name| (name, UnitOnly { marker: PhantomData }))
    }
}

struct UnitOnly<E> {
    marker: PhantomData<E>,
}

impl<'de, E: de::Error> de::VariantAccess<'de> for UnitOnly<E> {
    type Error = E;

    fn unit_variant(self) -> Result<(), E> {
        Ok(())
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, _seed: T) -> Result<T::Value, E> {
        Err(E::invalid_type(de::Unexpected::UnitVariant, &"newtype variant"))
    }

    fn tuple_variant<V: Visitor<'de>>(self, _len: usize, _visitor: V) -> Result<V::Value, E> {
        Err(E::invalid_type(de::Unexpected::UnitVariant, &"tuple variant"))
    }

    fn struct_variant<V: Visitor<'de>>(self, _fields: &'static [&'static str], _visitor: V) -> Result<V::Value, E> {
        Err(E::invalid_type(de::Unexpected::UnitVariant, &"struct variant"))
    }
}

/// What a `Spanned` asks for: its start, its end and its value, as a map.
struct Placed<T> {
    start: Option<usize>,
    end: Option<usize>,
    value: Option<T>,
}

impl<T> Placed<T> {
    fn new(value: T, span: Range<usize>) -> Self {
        Placed { start: Some(span.start), end: Some(span.end), value: Some(value) }
    }
}

impl<'de, T: IntoDeserializer<'de, Error>> de::MapAccess<'de> for Placed<T> {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Error> {
        let field = if self.start.is_some() {
            serde_spanned::__unstable::START_FIELD
        } else if self.end.is_some() {
            serde_spanned::__unstable::END_FIELD
        } else if self.value.is_some() {
            serde_spanned::__unstable::VALUE_FIELD
        } else {
            return Ok(None);
        };
        seed.deserialize(BorrowedStrDeserializer::new(field)).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Error> {
        if let Some(start) = self.start.take() {
            seed.deserialize(start.into_deserializer())
        } else if let Some(end) = self.end.take() {
            seed.deserialize(end.into_deserializer())
        } else {
            let value = self.value.take().expect("next_value_seed called before next_key_seed");
            seed.deserialize(value.into_deserializer())
        }
    }
}

struct When {
    date: Option<String>,
}

impl<'de> de::MapAccess<'de> for When {
    type Error = Error;

    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Error> {
        if self.date.is_none() {
            return Ok(None);
        }
        seed.deserialize(BorrowedStrDeserializer::new(toml_datetime::__unstable::FIELD)).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Error> {
        let date = self.date.take().expect("next_value_seed called before next_key_seed");
        seed.deserialize(date.into_deserializer())
    }
}
