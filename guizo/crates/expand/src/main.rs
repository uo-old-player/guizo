// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! expand [--feature F]... [--test] [--macro KIND:NAME:CRATE:ROOT,ROOT]... FILE...
//!
//! Writes out the derives, the attributes and the macros that a crate of macros defines, in each FILE. The
//! compiler has no such macros, so `from-cargo` runs this first, on a copy of the sources.
//!
//! Only the text of what is expanded changes. What a macro wrote stands on one line, where the macro
//! stood, so an error of the compiler names the line that a person knows.
//!
//! It works on the text of one file, so it sees no name that another file imports, and no derive that a
//! `macro_rules` macro writes.
mod table;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};
use quote::ToTokens;
use std::collections::HashSet;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, Data, DeriveInput, Expr, Fields, ImplItem, Item, Meta, Path, Token, TraitItem, UseTree};
use table::{table, Entry, Run};

/// What the compiler expands by itself, unless a file imports the name from elsewhere.
const BUILT_IN: &str = " Clone Copy Debug Default Eq Hash Ord PartialEq PartialOrd bench test ";

const KEYWORDS: &str = " as async await break const continue dyn else enum extern false fn for gen if impl in let \
    loop match mod move mut pub ref return static struct trait true type unsafe use where while abstract become \
    box do final macro override priv try typeof unsized virtual yield ";

/// A macro that this crate can reach, with the names of the crates that lead to it.
struct Known {
    entry: Entry,
    roots: Vec<String>,
}

/// A name that a `use` brings in. The name is `*` for all of a module.
struct Import {
    name: String,
    path: Vec<String>,
}

struct Edit {
    from: usize,
    to: usize,
    text: String,
}

struct Conditions {
    features: HashSet<String>,
    test: bool,
}

impl Conditions {
    fn holds(&self, meta: &Meta) -> bool {
        match meta {
            Meta::Path(path) => {
                path.is_ident("unix") || path.is_ident("debug_assertions") || path.is_ident("test") && self.test
            }
            Meta::NameValue(pair) => {
                let value = match &pair.value {
                    Expr::Lit(literal) => match &literal.lit {
                        syn::Lit::Str(text) => text.value(),
                        _ => return false,
                    },
                    _ => return false,
                };
                let name = pair.path.to_token_stream().to_string();
                match name.as_str() {
                    "feature" => self.features.contains(&value),
                    "target_os" => value == "linux",
                    "target_arch" => value == "x86_64",
                    "target_family" => value == "unix",
                    "target_env" => value == "gnu",
                    "target_endian" => value == "little",
                    "target_pointer_width" => value == "64",
                    "target_has_atomic" => ["8", "16", "32", "64", "ptr"].iter().any(|size| value == *size),
                    _ => false,
                }
            }
            Meta::List(list) => {
                let inner = match metas(list.tokens.clone()) {
                    Ok(inner) => inner,
                    Err(_) => return false,
                };
                if list.path.is_ident("all") {
                    inner.iter().all(|m| self.holds(m))
                } else if list.path.is_ident("any") {
                    inner.iter().any(|m| self.holds(m))
                } else if list.path.is_ident("not") {
                    inner.len() == 1 && !self.holds(&inner[0])
                } else {
                    false
                }
            }
        }
    }

    /// Whether what carries these attributes is there at all.
    fn present(&self, attributes: &[Attribute]) -> bool {
        attributes.iter().all(|a| match &a.meta {
            Meta::List(list) if list.path.is_ident("cfg") => match metas(list.tokens.clone()) {
                Ok(inner) => inner.iter().all(|m| self.holds(m)),
                Err(_) => true,
            },
            _ => true,
        })
    }

    /// A macro never sees a field that a condition takes away.
    fn keep_present(&self, fields: &mut Fields) {
        let kept = |list: &mut Punctuated<syn::Field, Token![,]>| {
            let all = std::mem::replace(list, Punctuated::new());
            for mut field in all {
                if self.present(&field.attrs) {
                    field.attrs.retain(|a| !a.path().is_ident("cfg"));
                    list.push(field);
                }
            }
        };
        match fields {
            Fields::Named(named) => kept(&mut named.named),
            Fields::Unnamed(unnamed) => kept(&mut unnamed.unnamed),
            Fields::Unit => {}
        }
    }
}

fn metas(tokens: TokenStream) -> syn::Result<Vec<Meta>> {
    let list = Punctuated::<Meta, Token![,]>::parse_terminated.parse2(tokens)?;
    Ok(list.into_iter().collect())
}

fn paths(tokens: TokenStream) -> syn::Result<Vec<Path>> {
    let list = Punctuated::<Path, Token![,]>::parse_terminated.parse2(tokens)?;
    Ok(list.into_iter().collect())
}

fn segments(path: &Path) -> Vec<String> {
    path.segments.iter().map(|s| plain(s.ident.to_string())).collect()
}

/// The place of tokens in the text that they were read from.
fn place(tokens: TokenStream) -> (usize, usize) {
    let (mut from, mut to) = (0, 0);
    for (count, token) in tokens.into_iter().enumerate() {
        let range = token.span().byte_range();
        if count == 0 {
            from = range.start;
        }
        to = range.end;
    }
    (from, to)
}

/// `r#name` is the same as `name`, unless it is a keyword.
fn plain(name: String) -> String {
    match name.strip_prefix("r#") {
        Some(rest) if !KEYWORDS.contains(&format!(" {} ", rest)) => rest.to_string(),
        _ => name,
    }
}

/// The tokens as text on one line.
fn write(tokens: TokenStream, out: &mut String) {
    let mut space = "";
    for token in tokens {
        if matches!(&token, TokenTree::Group(g) if g.delimiter() == Delimiter::None && g.stream().is_empty()) {
            continue;
        }
        out.push_str(space);
        space = " ";
        match token {
            TokenTree::Group(group) => {
                let (open, close) = match group.delimiter() {
                    Delimiter::Parenthesis => ("(", ")"),
                    Delimiter::Bracket => ("[", "]"),
                    Delimiter::Brace => ("{", "}"),
                    Delimiter::None => ("", ""),
                };
                out.push_str(open);
                write(group.stream(), out);
                out.push_str(close);
            }
            TokenTree::Punct(punct) => {
                out.push(punct.as_char());
                if punct.spacing() == Spacing::Joint {
                    space = "";
                }
            }
            TokenTree::Ident(ident) => out.push_str(&plain(ident.to_string())),
            TokenTree::Literal(literal) => out.push_str(&literal.to_string()),
        }
    }
}

fn written(tokens: TokenStream) -> String {
    let mut out = String::new();
    write(tokens, &mut out);
    out
}

fn attributes(item: &mut Item) -> Option<&mut Vec<Attribute>> {
    match item {
        Item::Const(i) => Some(&mut i.attrs),
        Item::Enum(i) => Some(&mut i.attrs),
        Item::Fn(i) => Some(&mut i.attrs),
        Item::ForeignMod(i) => Some(&mut i.attrs),
        Item::Impl(i) => Some(&mut i.attrs),
        Item::Mod(i) => Some(&mut i.attrs),
        Item::Static(i) => Some(&mut i.attrs),
        Item::Struct(i) => Some(&mut i.attrs),
        Item::Trait(i) => Some(&mut i.attrs),
        Item::Type(i) => Some(&mut i.attrs),
        Item::Union(i) => Some(&mut i.attrs),
        _ => None,
    }
}

struct Imports(Vec<Import>);

impl Imports {
    fn tree(&mut self, tree: &UseTree, before: &[String]) {
        let mut path = before.to_vec();
        match tree {
            UseTree::Path(next) => {
                path.push(plain(next.ident.to_string()));
                self.tree(&next.tree, &path);
            }
            UseTree::Name(last) => {
                let name = plain(last.ident.to_string());
                if name == "self" {
                    let name = path.last().cloned().unwrap_or_default();
                    self.0.push(Import { name, path });
                } else {
                    path.push(name.clone());
                    self.0.push(Import { name, path });
                }
            }
            UseTree::Rename(last) => {
                path.push(plain(last.ident.to_string()));
                self.0.push(Import { name: plain(last.rename.to_string()), path });
            }
            UseTree::Glob(_) => self.0.push(Import { name: "*".to_string(), path }),
            UseTree::Group(group) => {
                for one in group.items.iter() {
                    self.tree(one, before);
                }
            }
        }
    }
}

impl VisitMut for Imports {
    fn visit_item_mut(&mut self, item: &mut Item) {
        match item {
            Item::Use(item) => self.tree(&item.tree, &[]),
            Item::ExternCrate(item) => {
                let path = vec![plain(item.ident.to_string())];
                if item.attrs.iter().any(|a| a.path().is_ident("macro_use")) {
                    self.0.push(Import { name: "*".to_string(), path: path.clone() });
                }
                if let Some((_, name)) = &item.rename {
                    self.0.push(Import { name: name.to_string(), path });
                }
            }
            _ => visit_mut::visit_item_mut(self, item),
        }
    }
}

struct Finder<'a> {
    known: &'a [Known],
    conditions: &'a Conditions,
    imports: Vec<Import>,
    edits: Vec<Edit>,
    /// Whether the macro that comes next stands for a value.
    value: bool,
}

/// Whether a path can lead to a macro: by the name of a crate, or by a module of the crate itself.
fn leads(known: &Known, first: &str) -> bool {
    ["crate", "self", "super"].iter().any(|own| first == *own) || known.roots.iter().any(|root| root == first)
}

impl<'a> Finder<'a> {
    fn find(&self, kind: &str, path: &Path) -> Option<&'a Known> {
        let path = segments(path);
        let name = path.last()?;
        let named = |name: &String| {
            let name = name.clone();
            self.known.iter().filter(move |k| k.entry.kind == kind && k.entry.name == name.as_str())
        };
        if path.len() > 1 {
            // The first part can be a name that a `use` gave to a crate.
            let first = match self.imports.iter().find(|i| i.name == path[0]) {
                Some(import) => &import.path[0],
                None => &path[0],
            };
            return named(name).find(|k| leads(k, first));
        }
        for import in self.imports.iter().filter(|i| i.name == *name) {
            if let Some(found) = named(import.path.last()?).find(|k| leads(k, &import.path[0])) {
                return Some(found);
            }
        }
        let built_in = BUILT_IN.contains(&format!(" {} ", name));
        for import in self.imports.iter().filter(|i| i.name == "*") {
            // The `#[test]` below a `use super::*` is that of the compiler, also where `tokio` has one.
            if built_in && ["crate", "self", "super"].contains(&import.path[0].as_str()) {
                continue;
            }
            if let Some(found) = named(name).find(|k| leads(k, &import.path[0])) {
                return Some(found);
            }
        }
        // A file below another one can have the name from there. Only a derive is sure to be a macro.
        if kind == "derive" && !built_in && named(name).count() == 1 {
            return named(name).next();
        }
        None
    }

    fn replace(&mut self, place: (usize, usize), text: String) {
        self.edits.push(Edit { from: place.0, to: place.1, text });
    }

    /// Runs the attribute macro at this place in the list, if it is one. The item comes without it.
    fn attribute(&mut self, attribute: &Attribute, whole: TokenStream, item: TokenStream) -> bool {
        let known = match self.find("attribute", attribute.path()) {
            Some(known) => known,
            None => return false,
        };
        let arguments = match &attribute.meta {
            Meta::List(list) => list.tokens.clone(),
            _ => TokenStream::new(),
        };
        if let Run::Two(run) = &known.entry.run {
            let text = written(run(arguments, item));
            self.replace(place(whole), text);
        }
        true
    }

    /// Runs every derive that is known, and takes away the attributes that only those derives read.
    fn derives(&mut self, item: &Item) -> syn::Result<()> {
        let mut input: DeriveInput = syn::parse2(item.to_token_stream())?;
        let mut run: Vec<&'a Known> = Vec::new();
        for attribute in input.attrs.iter().filter(|a| a.path().is_ident("derive")) {
            let list = match &attribute.meta {
                Meta::List(list) => paths(list.tokens.clone())?,
                _ => continue,
            };
            let mut left: Vec<String> = Vec::new();
            let before = run.len();
            for path in list.iter() {
                match self.find("derive", path) {
                    Some(known) => run.push(known),
                    None => left.push(written(path.to_token_stream())),
                }
            }
            if run.len() > before {
                let text = if left.is_empty() { String::new() } else { format!("#[derive({})]", left.join(", ")) };
                self.replace(place(attribute.to_token_stream()), text);
            }
        }
        if run.is_empty() {
            return Ok(());
        }
        let helper = |a: &Attribute| run.iter().any(|k| k.entry.helpers.iter().any(|h| a.path().is_ident(*h)));
        let mut gone: Vec<(usize, usize)> = Vec::new();
        let mut look = |attributes: &[Attribute]| {
            for attribute in attributes.iter().filter(|a| helper(a)) {
                gone.push(place(attribute.to_token_stream()));
            }
        };
        look(&input.attrs);
        match &input.data {
            Data::Struct(data) => data.fields.iter().for_each(|f| look(&f.attrs)),
            Data::Enum(data) => {
                for variant in data.variants.iter() {
                    look(&variant.attrs);
                    variant.fields.iter().for_each(|f| look(&f.attrs));
                }
            }
            Data::Union(data) => data.fields.named.iter().for_each(|f| look(&f.attrs)),
        }
        for one in gone {
            self.replace(one, String::new());
        }

        let (_, end) = place(item.to_token_stream());
        input.attrs.retain(|a| !a.path().is_ident("derive"));
        match &mut input.data {
            Data::Struct(data) => self.conditions.keep_present(&mut data.fields),
            Data::Enum(data) => {
                let all = std::mem::replace(&mut data.variants, Punctuated::new());
                for mut variant in all {
                    if self.conditions.present(&variant.attrs) {
                        variant.attrs.retain(|a| !a.path().is_ident("cfg"));
                        self.conditions.keep_present(&mut variant.fields);
                        data.variants.push(variant);
                    }
                }
            }
            Data::Union(_) => {}
        }
        let guard: Vec<Attribute> = input.attrs.iter().filter(|a| a.path().is_ident("cfg")).cloned().collect();
        let mut text = String::new();
        if self.conditions.present(&guard) {
            for known in run {
                if let Run::One(run) = &known.entry.run {
                    text.push(' ');
                    text.push_str(&written(run(input.to_token_stream())));
                }
            }
        }
        self.replace((end, end), text);
        Ok(())
    }

    /// The macros inside the tokens of another macro, as in `vec![html!(..)]`. Each stands for a value.
    fn inside(&mut self, tokens: TokenStream) {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        for (at, token) in tokens.iter().enumerate() {
            let group = match token {
                TokenTree::Group(group) => group,
                _ => continue,
            };
            let mut start = at;
            if at >= 2 && punct(&tokens[at - 1], '!') && matches!(&tokens[at - 2], TokenTree::Ident(_)) {
                start = at - 2;
                while start >= 3 && punct(&tokens[start - 1], ':') && punct(&tokens[start - 2], ':') {
                    if !matches!(&tokens[start - 3], TokenTree::Ident(_)) {
                        break;
                    }
                    start -= 3;
                }
            }
            if start < at {
                let path: TokenStream = tokens[start..at - 1].iter().cloned().collect();
                let whole: TokenStream = tokens[start..=at].iter().cloned().collect();
                let found = match syn::parse2::<Path>(path) {
                    Ok(path) => self.find("function", &path),
                    Err(_) => None,
                };
                if let Some(known) = found {
                    self.function(known, whole, group.stream(), true);
                    continue;
                }
            }
            self.inside(group.stream());
        }
    }

    /// A call that stands for items. A `;` after it goes with it, since none may follow an item.
    fn items(&mut self, call: &syn::Macro, end: &Option<syn::Token![;]>) -> bool {
        match (end, self.find("function", &call.path)) {
            (Some(end), Some(known)) => {
                let mut whole = call.to_token_stream();
                end.to_tokens(&mut whole);
                self.function(known, whole, call.tokens.clone(), false);
                true
            }
            _ => false,
        }
    }

    fn function(&mut self, known: &Known, whole: TokenStream, tokens: TokenStream, value: bool) {
        if let Run::One(run) = &known.entry.run {
            let made = run(tokens);
            let one = value && syn::parse2::<Expr>(made.clone()).is_ok();
            let text = written(made);
            let text = match (value, one) {
                (false, _) => text,
                (true, true) => format!("({})", text),
                (true, false) => format!("{{ {} }}", text),
            };
            self.replace(place(whole), text);
        }
    }
}

fn punct(token: &TokenTree, wanted: char) -> bool {
    match token {
        TokenTree::Punct(punct) => punct.as_char() == wanted,
        _ => false,
    }
}

impl<'a> VisitMut for Finder<'a> {
    fn visit_item_mut(&mut self, item: &mut Item) {
        let whole = item.to_token_stream();
        let list: Vec<Attribute> = match attributes(item) {
            Some(list) => list.clone(),
            None => Vec::new(),
        };
        let before = self.edits.len();
        for attribute in list.iter() {
            self.visit_attribute_mut(&mut attribute.clone());
        }
        if self.edits.len() > before {
            // A condition was opened. What it holds comes in the next round.
            return;
        }
        for (at, attribute) in list.iter().enumerate() {
            if attribute.path().is_ident("derive") {
                break;
            }
            let mut rest = item.clone();
            if let Some(rest) = attributes(&mut rest) {
                rest.remove(at);
            }
            if self.attribute(attribute, whole.clone(), rest.to_token_stream()) {
                return;
            }
        }
        if matches!(item, Item::Macro(call) if self.items(&call.mac, &call.semi_token)) {
            return;
        }
        visit_mut::visit_item_mut(self, item);
        if self.edits.len() == before && matches!(item, Item::Struct(_) | Item::Enum(_) | Item::Union(_)) {
            if let Err(error) = self.derives(item) {
                self.replace((place(whole).1, place(item.to_token_stream()).1), written(error.to_compile_error()));
            }
        }
    }

    fn visit_impl_item_mut(&mut self, item: &mut ImplItem) {
        if let ImplItem::Fn(function) = item {
            for (at, attribute) in function.attrs.iter().enumerate() {
                let mut rest = function.clone();
                rest.attrs.remove(at);
                if self.attribute(attribute, function.to_token_stream(), rest.to_token_stream()) {
                    return;
                }
            }
        }
        if matches!(item, ImplItem::Macro(call) if self.items(&call.mac, &call.semi_token)) {
            return;
        }
        visit_mut::visit_impl_item_mut(self, item);
    }

    fn visit_trait_item_mut(&mut self, item: &mut TraitItem) {
        if let TraitItem::Fn(function) = item {
            for (at, attribute) in function.attrs.iter().enumerate() {
                let mut rest = function.clone();
                rest.attrs.remove(at);
                if self.attribute(attribute, function.to_token_stream(), rest.to_token_stream()) {
                    return;
                }
            }
        }
        if matches!(item, TraitItem::Macro(call) if self.items(&call.mac, &call.semi_token)) {
            return;
        }
        visit_mut::visit_trait_item_mut(self, item);
    }

    /// Opens `#[cfg_attr(condition, ..)]` where it holds and has something to expand, or to take away.
    fn visit_attribute_mut(&mut self, attribute: &mut Attribute) {
        let list = match &attribute.meta {
            Meta::List(list) if list.path.is_ident("cfg_attr") => list,
            _ => return,
        };
        let inner = match metas(list.tokens.clone()) {
            Ok(inner) if !inner.is_empty() => inner,
            _ => return,
        };
        let known = self.known;
        let ours = inner[1..].iter().any(|m| {
            m.path().is_ident("derive")
                || self.find("attribute", m.path()).is_some()
                || known.iter().any(|k| k.entry.helpers.iter().any(|h| m.path().is_ident(*h)))
        });
        if ours && self.conditions.holds(&inner[0]) {
            let text: Vec<String> = inner[1..].iter().map(|m| format!("#[{}]", written(m.to_token_stream()))).collect();
            self.replace(place(attribute.to_token_stream()), text.join(" "));
        }
    }

    fn visit_expr_mut(&mut self, expression: &mut Expr) {
        if let Expr::Macro(_) = expression {
            self.value = true;
        }
        visit_mut::visit_expr_mut(self, expression);
    }

    fn visit_macro_mut(&mut self, call: &mut syn::Macro) {
        let value = std::mem::replace(&mut self.value, false);
        match self.find("function", &call.path) {
            Some(known) => self.function(known, call.to_token_stream(), call.tokens.clone(), value),
            None if call.path.is_ident("macro_rules") => {}
            None => self.inside(call.tokens.clone()),
        }
    }
}

/// One round over a text: the text with what was found expanded, or None if there was nothing.
fn round(text: &str, known: &[Known], conditions: &Conditions) -> syn::Result<Option<String>> {
    let mut file = syn::parse_file(text)?;
    let mut imports = Imports(Vec::new());
    imports.visit_file_mut(&mut file);
    let mut finder = Finder { known, conditions, imports: imports.0, edits: Vec::new(), value: false };
    finder.visit_file_mut(&mut file);
    let mut edits = finder.edits;
    if edits.is_empty() {
        return Ok(None);
    }
    edits.sort_by_key(|e| (e.from, e.to));
    let mut out = String::new();
    let mut at = 0;
    for edit in edits {
        if edit.from < at {
            continue; // Inside what was just replaced.
        }
        out.push_str(&text[at..edit.from]);
        out.push_str(&edit.text);
        // As many lines as before, so that what follows keeps its number.
        let lines = |t: &str| t.bytes().filter(|b| *b == b'\n').count();
        for _ in lines(&edit.text)..lines(&text[edit.from..edit.to]) {
            out.push('\n');
        }
        at = edit.to;
    }
    out.push_str(&text[at..]);
    Ok(Some(out))
}

fn fail(text: String) -> ! {
    eprintln!("expand: {}", text);
    std::process::exit(1)
}

fn main() {
    let mut conditions = Conditions { features: HashSet::new(), test: false };
    let mut known: Vec<Known> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        match word.as_str() {
            "--test" => conditions.test = true,
            "--feature" => {
                conditions.features.insert(words.next().unwrap_or_default());
            }
            "--macro" => {
                let said = words.next().unwrap_or_default();
                let parts: Vec<&str> = said.split(':').collect();
                if parts.len() != 4 {
                    fail(format!("--macro KIND:NAME:CRATE:ROOTS, and not {}", said));
                }
                let entry = table().into_iter().find(|e| {
                    e.kind == parts[0] && e.name == parts[1] && e.package == parts[2]
                });
                match entry {
                    Some(entry) => {
                        let roots = parts[3].split(',').map(|r| r.to_string()).collect();
                        known.push(Known { entry, roots });
                    }
                    None => fail(format!("this program was built without {}", said)),
                }
            }
            _ => files.push(word),
        }
    }
    for file in files {
        let mut text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) => fail(format!("{}: {}", file, error)),
        };
        let mut rounds = 0;
        loop {
            match round(&text, &known, &conditions) {
                Ok(Some(next)) => text = next,
                Ok(None) => break,
                // A file that is no Rust by itself, as a template is, stays as it was.
                Err(_) if rounds == 0 => break,
                Err(error) => {
                    let _ = std::fs::write(format!("{}.expanded", file), &text);
                    fail(format!("{}: a macro wrote what is no Rust: {} ({}.expanded)", file, error, file))
                }
            }
            rounds += 1;
            if rounds > 64 {
                fail(format!("{}: the macros write macros without an end", file));
            }
        }
        if rounds > 0 {
            if let Err(error) = std::fs::write(&file, &text) {
                fail(format!("{}: {}", file, error));
            }
        }
    }
}
