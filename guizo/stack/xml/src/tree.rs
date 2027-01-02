// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A document as a tree.

use std::sync::Arc;

/// The address that the prefix `xml` stands for, in every document.
pub(crate) const XML_SPACE: &str = "http://www.w3.org/XML/1998/namespace";

/// The name of an element or an attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    /// The address of the namespace, which many names share.
    pub space: Option<Arc<str>>,
    /// What stands for that address in the document, or nothing. Another document may use another prefix, so compare
    /// `space` and `local`.
    pub prefix: String,
    pub local: String,
}

impl Name {
    /// A name in no namespace.
    pub fn new(local: &str) -> Name {
        Name { space: None, prefix: String::new(), local: local.to_string() }
    }

    /// A name in the namespace of that address. An attribute needs a prefix, and an element does not.
    pub fn within(space: &str, prefix: &str, local: &str) -> Name {
        Name { space: Some(Arc::from(space)), prefix: prefix.to_string(), local: local.to_string() }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub name: Name,
    pub value: String,
}

/// An element or a text. Two texts never stand side by side in a tree that was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    Element(Element),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub name: Name,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
}

impl Element {
    /// An element with nothing in it.
    pub fn new(name: Name) -> Element {
        Element { name, attributes: Vec::new(), children: Vec::new() }
    }

    /// The same with one attribute more, in no namespace.
    pub fn with(mut self, name: &str, value: &str) -> Element {
        self.attributes.push(Attribute { name: Name::new(name), value: value.to_string() });
        self
    }

    /// The same with one element more at its end.
    pub fn holding(mut self, child: Element) -> Element {
        self.children.push(Node::Element(child));
        self
    }

    /// The same with a text more at its end.
    pub fn saying(mut self, text: &str) -> Element {
        self.children.push(Node::Text(text.to_string()));
        self
    }

    /// The value of the attribute of that name in no namespace.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|it| it.name.space.is_none() && it.name.local == name).map(|it| it.value.as_str())
    }

    /// The elements in this one, one level down.
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|it| if let Node::Element(element) = it { Some(element) } else { None })
    }

    /// The first element in this one with that name, in any namespace.
    pub fn child(&self, local: &str) -> Option<&Element> {
        self.elements().find(|it| it.name.local == local)
    }

    /// The text of this element, without that of the elements in it.
    pub fn text(&self) -> String {
        self.children.iter().filter_map(|it| if let Node::Text(text) = it { Some(text.as_str()) } else { None }).collect()
    }
}
