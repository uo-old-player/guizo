// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Writing a document.

use std::collections::hash_map::RandomState;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::chars::{is_allowed, is_name};
use crate::tree::{Element, Name, Node, XML_SPACE};
use crate::DEEPEST;

/// The document of that element, in UTF-8, with a first line that says so. What it gives reads back as the same tree.
/// It declares each namespace where it is first needed. An error says what XML has no way to write: a name with a
/// space, a character such as `\0`, or two attributes of one name.
pub fn write(root: &Element) -> Result<String, String> {
    let mut out = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".to_string();
    element(root, &mut out, &mut Spaces::with_hasher(RandomState::new()), 0)?;
    out.push('\n');
    Ok(out)
}

/// What each prefix means where the writer is, the last one last, and how deep the element is that declares it.
type Spaces = HashMap<String, Vec<(Option<Arc<str>>, usize)>, RandomState>;

fn element(it: &Element, out: &mut String, spaces: &mut Spaces, depth: usize) -> Result<(), String> {
    if depth >= DEEPEST {
        return Err(format!("elements deeper than {DEEPEST}"));
    }
    let mut declared = Vec::new();
    out.push('<');
    put_name(&it.name, out)?;
    declare(&it.name, out, spaces, &mut declared, depth)?;
    let mut names = HashSet::with_hasher(RandomState::new());
    for attribute in &it.attributes {
        let name = &attribute.name;
        if name.space.is_some() && name.prefix.is_empty() {
            return Err(format!("the attribute {:?} is in a namespace and has no prefix", name.local));
        }
        if !names.insert((name.space.as_deref(), name.local.as_str())) {
            return Err(format!("the attribute {:?} comes twice", name.local));
        }
        if name.space.is_some() {
            declare(name, out, spaces, &mut declared, depth)?;
        }
        out.push(' ');
        put_name(name, out)?;
        out.push_str("=\"");
        put_text(&attribute.value, true, out)?;
        out.push('"');
    }
    if it.children.is_empty() {
        out.push_str("/>");
    } else {
        out.push('>');
        for child in &it.children {
            match child {
                Node::Element(child) => element(child, out, spaces, depth + 1)?,
                Node::Text(text) => put_text(text, false, out)?,
            }
        }
        out.push_str("</");
        put_name(&it.name, out)?;
        out.push('>');
    }
    for prefix in declared {
        if let Some(meanings) = spaces.get_mut(&prefix) {
            meanings.pop();
        }
    }
    Ok(())
}

/// Writes what the prefix of a name means, if it does not mean that already, and adds it to what this element
/// declared.
fn declare(name: &Name, out: &mut String, spaces: &mut Spaces, declared: &mut Vec<String>, depth: usize) -> Result<(), String> {
    let known = spaces.get(&name.prefix).and_then(|it| it.last());
    let meaning = known.and_then(|it| it.0.as_deref());
    if name.prefix == "xml" && name.space.as_deref() == Some(XML_SPACE) || (meaning == name.space.as_deref() && (name.prefix.is_empty() || meaning.is_some())) {
        return Ok(());
    }
    let address = name.space.as_deref().unwrap_or("");
    let taken = known.is_some_and(|it| it.1 == depth);
    let kept = matches!(name.prefix.as_str(), "xml" | "xmlns") || matches!(address, XML_SPACE | "http://www.w3.org/2000/xmlns/");
    if taken || kept || (address.is_empty() && !name.prefix.is_empty()) {
        return Err(format!("the prefix {:?} can't stand for {address:?} here", name.prefix));
    }
    out.push_str(if name.prefix.is_empty() { " xmlns" } else { " xmlns:" });
    out.push_str(&name.prefix);
    out.push_str("=\"");
    put_text(address, true, out)?;
    out.push('"');
    spaces.entry(name.prefix.clone()).or_default().push((name.space.clone(), depth));
    declared.push(name.prefix.clone());
    Ok(())
}

fn put_name(name: &Name, out: &mut String) -> Result<(), String> {
    if !is_name(&name.local) || !(name.prefix.is_empty() || is_name(&name.prefix)) || (name.prefix.is_empty() && name.local == "xmlns") {
        return Err(format!("{:?} is no name", name.local));
    }
    if !name.prefix.is_empty() {
        out.push_str(&name.prefix);
        out.push(':');
    }
    out.push_str(&name.local);
    Ok(())
}

fn put_text(text: &str, in_attribute: bool, out: &mut String) -> Result<(), String> {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            // As itself it would read back as the end of a line.
            '\r' => out.push_str("&#13;"),
            '"' if in_attribute => out.push_str("&quot;"),
            '\n' if in_attribute => out.push_str("&#10;"),
            '\t' if in_attribute => out.push_str("&#9;"),
            c if is_allowed(c) => out.push(c),
            c => return Err(format!("XML has no way to write the character {c:?}")),
        }
    }
    Ok(())
}
