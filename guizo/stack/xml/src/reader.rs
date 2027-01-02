// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Reading a document.

use std::borrow::Cow;
use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::chars::{is_allowed, is_in_name, is_name, is_space};
use crate::tree::{Attribute, Element, Name, Node, XML_SPACE};
use crate::{Error, Limits, What, DEEPEST};

const XMLNS_SPACE: &str = "http://www.w3.org/2000/xmlns/";

/// A piece of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// An element starts. The declarations of namespaces are not among the attributes.
    Start(Name, Vec<Attribute>),
    /// A run of text, with its references read. A comment or a CDATA section splits it in several.
    Text(String),
    /// The last element that started ends. `<a/>` gives a start and an end.
    End,
}

/// An address of a namespace, and a number that stands for it, since an address can be long.
type Space = (u32, Arc<str>);

/// Reads a document piece by piece.
pub struct Reader<'a> {
    text: &'a str,
    at: usize,
    limits: Limits,
    parts: usize,
    /// The elements that did not end, each with its name as written and the prefixes that it declares.
    open: Vec<(&'a str, Vec<&'a str>)>,
    /// What each prefix means here, the last one first. The empty prefix is that of names without one.
    spaces: HashMap<&'a str, Vec<Option<Space>>, RandomState>,
    /// Each address that was declared.
    known: HashMap<Arc<str>, u32, RandomState>,
    has_root: bool,
    /// The last start was `<a/>`, so its end comes next.
    ends: bool,
}

/// Reads a whole document from its bytes.
pub fn parse(bytes: &[u8], limits: Limits) -> Result<Element, Error> {
    let text = decode(bytes)?;
    parse_text(&text, limits)
}

/// The same for a text. What its first line says of an encoding does not count.
pub fn parse_text(text: &str, limits: Limits) -> Result<Element, Error> {
    let mut reader = Reader::new(text, limits)?;
    let mut open: Vec<Element> = Vec::new();
    let mut root = None;
    while let Some(event) = reader.next()? {
        match event {
            Event::Start(name, attributes) => open.push(Element { name, attributes, children: Vec::new() }),
            Event::Text(more) => {
                let Some(parent) = open.last_mut() else { continue };
                if let Some(Node::Text(text)) = parent.children.last_mut() {
                    text.push_str(&more);
                } else {
                    parent.children.push(Node::Text(more));
                }
            }
            Event::End => {
                let Some(element) = open.pop() else { continue };
                match open.last_mut() {
                    Some(parent) => parent.children.push(Node::Element(element)),
                    None => root = Some(element),
                }
            }
        }
    }
    root.ok_or_else(|| reader.wrong("there is no element"))
}

/// The text of those bytes, in the encoding that the document says it is in.
fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, Error> {
    let at_start = |what| Error { what, line: 1, column: 1 };
    if bytes.starts_with(b"\xff\xfe") || bytes.starts_with(b"\xfe\xff") || bytes.iter().take(4).any(|&byte| byte == 0) {
        return Err(at_start(What::Encoding("UTF-16".to_string())));
    }
    let marked = bytes.starts_with(b"\xef\xbb\xbf");
    let body = if marked { &bytes[3..] } else { bytes };
    // The first line has only ASCII, so it can be read before the encoding is known. If it is wrong, the reader says so.
    let size = if body.starts_with(b"<?xml") { body.windows(2).position(|it| it == b"?>").map_or(0, |it| it + 2) } else { 0 };
    let head: String = body[..size].iter().map(|&byte| char::from(byte)).collect();
    let named = declaration(&head).ok().and_then(|(_, named)| named);
    match named.map(str::to_ascii_lowercase).as_deref() {
        None | Some("utf-8" | "utf8") => {}
        Some("us-ascii" | "ascii") if bytes.is_ascii() => {}
        Some("iso-8859-1" | "latin1" | "latin-1") if !marked => {
            return Ok(Cow::Owned(bytes.iter().map(|&byte| char::from(byte)).collect()));
        }
        Some(_) => return Err(at_start(What::Encoding(named.unwrap_or_default().to_string()))),
    }
    std::str::from_utf8(bytes).map(Cow::Borrowed).map_err(|error| {
        let good = String::from_utf8_lossy(&bytes[..error.valid_up_to()]);
        place(&good, good.len(), What::Broken("bytes that are not UTF-8"))
    })
}

/// An error at a place of the text.
fn place(text: &str, at: usize, what: What) -> Error {
    let before = &text[..at];
    let start = before.rfind('\n').map_or(0, |it| it + 1);
    Error { what, line: before.matches('\n').count() + 1, column: before[start..].chars().count() + 1 }
}

/// How long `<?xml ... ?>` is, and the encoding that it names. Nothing if the text starts with another thing. An error
/// is the rule that it breaks.
fn declaration(text: &str) -> Result<(usize, Option<&str>), &'static str> {
    let Some(rest) = text.strip_prefix("<?xml").filter(|rest| rest.starts_with(is_space)) else { return Ok((0, None)) };
    let end = rest.find("?>").ok_or("the first line does not end")?;
    let mut rest = &rest[..end];
    let mut encoding = None;
    // The place in the order that the names have to be in.
    let mut last = 0;
    while !rest.trim_start_matches(is_space).is_empty() {
        let trimmed = rest.trim_start_matches(is_space);
        let (name, after) = trimmed.split_once('=').ok_or("the first line is broken")?;
        let after = after.trim_start_matches(is_space);
        let quote = after.chars().next().filter(|&c| c == '"' || c == '\'').ok_or("the first line is broken")?;
        let (value, next) = after[1..].split_once(quote).ok_or("the first line is broken")?;
        let turn = match name.trim_end_matches(is_space) {
            "version" if value.strip_prefix("1.").is_some_and(|it| !it.is_empty() && it.bytes().all(|b| b.is_ascii_digit())) => 1,
            "encoding" if value.starts_with(|c: char| c.is_ascii_alphabetic()) && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) => 2,
            "standalone" if value == "yes" || value == "no" => 3,
            _ => return Err("the first line is broken"),
        };
        if turn <= last || (last == 0 && turn != 1) || trimmed.len() == rest.len() {
            return Err("the first line is broken");
        }
        if turn == 2 {
            encoding = Some(value);
        }
        last = turn;
        rest = next;
    }
    if last == 0 { Err("the first line has no version") } else { Ok((5 + end + 2, encoding)) }
}

impl<'a> Reader<'a> {
    /// Starts to read. The first line may be wrong already.
    pub fn new(text: &'a str, limits: Limits) -> Result<Reader<'a>, Error> {
        let limits = Limits { depth: limits.depth.min(DEEPEST), ..limits };
        let mut known = HashMap::with_hasher(RandomState::new());
        known.insert(Arc::from(XML_SPACE), 0);
        let mut spaces = HashMap::with_hasher(RandomState::new());
        spaces.insert("xml", vec![Some((0, Arc::from(XML_SPACE)))]);
        let mut reader = Reader { text, at: 0, limits, parts: 0, open: Vec::new(), spaces, known, has_root: false, ends: false };
        reader.eat("\u{feff}");
        let (size, _) = declaration(reader.rest()).map_err(|rule| reader.wrong(rule))?;
        reader.at += size;
        Ok(reader)
    }

    /// The next piece, or nothing after the end of the document. After an error there is nothing more to read.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<Event>, Error> {
        if self.ends {
            self.ends = false;
            self.leave();
            return Ok(Some(Event::End));
        }
        loop {
            if self.open.is_empty() {
                self.skip_space();
                if self.rest().is_empty() {
                    return if self.has_root { Ok(None) } else { Err(self.wrong("there is no element")) };
                }
            }
            if !self.rest().starts_with('<') {
                if self.open.is_empty() {
                    return Err(self.wrong("text outside of the element"));
                }
                return self.run_of_text().map(Some);
            }
            if self.eat("<!--") {
                let start = self.at;
                let end = self.find("--", "a comment does not end")?;
                self.all_allowed(start, end)?;
                self.at = end + 2;
                if !self.eat(">") {
                    return Err(self.wrong("`--` in a comment"));
                }
            } else if self.eat("<?") {
                self.instruction()?;
            } else if self.eat("<![CDATA[") {
                if self.open.is_empty() {
                    return Err(self.wrong("text outside of the element"));
                }
                let start = self.at;
                let end = self.find("]]>", "a CDATA section does not end")?;
                self.all_allowed(start, end)?;
                self.at = end + 3;
                self.count()?;
                return Ok(Some(Event::Text(line_ends(&self.text[start..end]).into_owned())));
            } else if self.rest().starts_with("<!DOCTYPE") {
                return Err(self.error(What::Dtd));
            } else if self.eat("</") {
                return self.end().map(Some);
            } else if self.open.is_empty() && self.has_root {
                return Err(self.wrong("a second element"));
            } else {
                self.at += 1;
                return self.start().map(Some);
            }
        }
    }

    // ---- small steps -------------------------------------------------------------------------------------------

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn eat(&mut self, what: &str) -> bool {
        let there = self.rest().starts_with(what);
        if there {
            self.at += what.len();
        }
        there
    }

    fn skip_space(&mut self) -> bool {
        let before = self.at;
        self.at = self.text.len() - self.rest().trim_start_matches(is_space).len();
        self.at > before
    }

    fn find(&self, what: &str, otherwise: &'static str) -> Result<usize, Error> {
        self.rest().find(what).map(|it| self.at + it).ok_or_else(|| self.wrong(otherwise))
    }

    fn error(&self, what: What) -> Error {
        place(self.text, self.at, what)
    }

    fn wrong(&self, rule: &'static str) -> Error {
        self.error(What::Broken(rule))
    }

    fn all_allowed(&mut self, start: usize, end: usize) -> Result<(), Error> {
        if let Some(bad) = self.text[start..end].find(|c| !is_allowed(c)) {
            self.at = start + bad;
            return Err(self.wrong("a character that XML does not take"));
        }
        Ok(())
    }

    fn count(&mut self) -> Result<(), Error> {
        self.parts += 1;
        if self.parts > self.limits.parts { Err(self.error(What::TooMany)) } else { Ok(()) }
    }

    /// A name as it is written, with its prefix and what is behind it.
    fn name(&mut self) -> Result<(&'a str, &'a str, &'a str), Error> {
        let rest = self.rest();
        let end = rest.find(|c| !is_in_name(c) && c != ':').unwrap_or(rest.len());
        let whole = &rest[..end];
        let (prefix, local) = whole.split_once(':').unwrap_or(("", whole));
        if !is_name(local) || (whole.contains(':') && !is_name(prefix)) {
            return Err(self.wrong("there is no name where one has to be"));
        }
        self.at += end;
        Ok((whole, prefix, local))
    }

    // ---- the parts of a document -------------------------------------------------------------------------------

    fn instruction(&mut self) -> Result<(), Error> {
        let (target, prefix, _) = self.name()?;
        if !prefix.is_empty() {
            return Err(self.wrong("a colon in the name of an instruction"));
        }
        if target.eq_ignore_ascii_case("xml") {
            return Err(self.wrong("`<?xml` is not at the start"));
        }
        let start = self.at;
        let end = self.find("?>", "an instruction does not end")?;
        if end > start && !self.rest().starts_with(is_space) {
            return Err(self.wrong("no space after the name of an instruction"));
        }
        self.all_allowed(start, end)?;
        self.at = end + 2;
        Ok(())
    }

    fn run_of_text(&mut self) -> Result<Event, Error> {
        let start = self.at;
        let end = self.find("<", "the document ends inside of an element")?;
        if let Some(bad) = self.text[start..end].find("]]>") {
            self.at = start + bad;
            return Err(self.wrong("`]]>` in a text"));
        }
        self.count()?;
        let text = self.value(start, end, false)?;
        self.at = end;
        Ok(Event::Text(text))
    }

    /// The text between two places, with its references read. In an attribute, each space or end of a line is a space.
    fn value(&mut self, start: usize, end: usize, in_attribute: bool) -> Result<String, Error> {
        self.all_allowed(start, end)?;
        let mut out = String::with_capacity(end - start);
        let mut at = start;
        while at < end {
            let rest = &self.text[at..end];
            let next = rest.find('&').unwrap_or(rest.len());
            let plain = line_ends(&rest[..next]);
            if in_attribute {
                out.extend(plain.chars().map(|c| if is_space(c) { ' ' } else { c }));
            } else {
                out.push_str(&plain);
            }
            at += next;
            if at == end {
                break;
            }
            self.at = at;
            let size = self.text[at..end].find(';').ok_or_else(|| self.wrong("`&` without `;`"))?;
            out.push(self.reference(&self.text[at + 1..at + size])?);
            at += size + 1;
        }
        Ok(out)
    }

    /// The character that stands behind `&name;`.
    fn reference(&self, name: &str) -> Result<char, Error> {
        let digits = name.strip_prefix('#');
        let number = match digits.map(|it| (it, it.strip_prefix('x'))) {
            None => {
                return match name {
                    "lt" => Ok('<'),
                    "gt" => Ok('>'),
                    "amp" => Ok('&'),
                    "quot" => Ok('"'),
                    "apos" => Ok('\''),
                    _ if is_name(name) => Err(self.error(What::Entity(name.to_string()))),
                    _ => Err(self.wrong("`&` is not the start of a reference")),
                };
            }
            // `from_str_radix` takes a sign, and XML does not.
            Some((_, Some(hex))) if hex.bytes().all(|b| b.is_ascii_hexdigit()) => u32::from_str_radix(hex, 16),
            Some((decimal, None)) if decimal.bytes().all(|b| b.is_ascii_digit()) => decimal.parse(),
            _ => return Err(self.wrong("a reference that is no number")),
        };
        number.ok().and_then(char::from_u32).filter(|&c| is_allowed(c)).ok_or_else(|| self.wrong("a reference to no character of XML"))
    }

    fn end(&mut self) -> Result<Event, Error> {
        let name = self.name()?.0;
        if self.open.last().map(|(open, _)| *open) != Some(name) {
            return Err(self.wrong("an end that is not of the last element"));
        }
        self.skip_space();
        if !self.eat(">") {
            return Err(self.wrong("an end without `>`"));
        }
        self.leave();
        Ok(Event::End)
    }

    /// Forgets what the last element declared.
    fn leave(&mut self) {
        let Some((_, declared)) = self.open.pop() else { return };
        for prefix in declared {
            if let Some(meanings) = self.spaces.get_mut(prefix) {
                meanings.pop();
            }
        }
    }

    fn start(&mut self) -> Result<Event, Error> {
        if self.open.len() >= self.limits.depth {
            return Err(self.error(What::TooDeep));
        }
        self.count()?;
        let (whole, prefix, local) = self.name()?;
        let mut names = HashSet::with_hasher(RandomState::new());
        let mut found: Vec<(&'a str, &'a str, String, usize)> = Vec::new();
        let mut declared = Vec::new();
        loop {
            let spaced = self.skip_space();
            if self.eat(">") {
                break;
            }
            if self.eat("/>") {
                self.ends = true;
                break;
            }
            if self.rest().is_empty() {
                return Err(self.wrong("the document ends inside of a tag"));
            }
            if !spaced {
                return Err(self.wrong("no space before an attribute"));
            }
            self.count()?;
            let at = self.at;
            let (name, prefix, local) = self.name()?;
            if !names.insert(name) {
                self.at = at;
                return Err(self.wrong("an attribute comes twice"));
            }
            self.skip_space();
            if !self.eat("=") {
                return Err(self.wrong("an attribute without `=`"));
            }
            self.skip_space();
            let quote = if self.eat("\"") { "\"" } else if self.eat("'") { "'" } else { return Err(self.wrong("an attribute without quotes")) };
            let start = self.at;
            let end = self.find(quote, "an attribute does not end")?;
            if let Some(bad) = self.text[start..end].find('<') {
                self.at = start + bad;
                return Err(self.wrong("`<` in an attribute"));
            }
            let value = self.value(start, end, true)?;
            self.at = at;
            if name == "xmlns" {
                self.declare("", &value)?;
                declared.push("");
            } else if prefix == "xmlns" {
                self.declare(local, &value)?;
                declared.push(local);
            } else {
                found.push((prefix, local, value, at));
            }
            self.at = end + 1;
        }
        let after = self.at;
        self.open.push((whole, declared));
        self.has_root = true;
        let name = self.resolve(prefix, local, false)?.1;
        let mut attributes = Vec::with_capacity(found.len());
        // Two prefixes can stand for one address, so two attributes that look different can be one.
        let mut pairs = HashSet::with_hasher(RandomState::new());
        for (prefix, local, value, at) in found {
            self.at = at;
            let (number, name) = self.resolve(prefix, local, true)?;
            if number.is_some_and(|number| !pairs.insert((number, local))) {
                return Err(self.wrong("an attribute comes twice"));
            }
            attributes.push(Attribute { name, value });
        }
        self.at = after;
        Ok(Event::Start(name, attributes))
    }

    /// Gives a prefix its meaning, up to the end of the element.
    fn declare(&mut self, prefix: &'a str, address: &str) -> Result<(), Error> {
        if prefix == "xmlns" || address == XMLNS_SPACE || (prefix == "xml") != (address == XML_SPACE) {
            return Err(self.wrong("a declaration of a prefix that XML keeps"));
        }
        if !prefix.is_empty() && address.is_empty() {
            return Err(self.wrong("a prefix without an address"));
        }
        let space = if address.is_empty() {
            None
        } else if let Some((shared, &number)) = self.known.get_key_value(address) {
            Some((number, shared.clone()))
        } else {
            let (shared, number): (Arc<str>, u32) = (Arc::from(address), self.known.len() as u32);
            self.known.insert(shared.clone(), number);
            Some((number, shared))
        };
        self.spaces.entry(prefix).or_default().push(space);
        Ok(())
    }

    /// A name with its namespace, and the number of that. An attribute without a prefix has none.
    fn resolve(&self, prefix: &str, local: &str, is_attribute: bool) -> Result<(Option<u32>, Name), Error> {
        let space = if prefix.is_empty() && is_attribute { None } else { self.spaces.get(prefix).and_then(|it| it.last()).cloned().flatten() };
        if !prefix.is_empty() && space.is_none() {
            return Err(self.error(What::Prefix(prefix.to_string())));
        }
        let (number, space) = space.unzip();
        Ok((number, Name { space, prefix: prefix.to_string(), local: local.to_string() }))
    }
}

/// The text with each end of a line as `\n`.
fn line_ends(text: &str) -> Cow<'_, str> {
    if text.contains('\r') { Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n")) } else { Cow::Borrowed(text) }
}
