// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! An app of `ui-state` as a view of the window: its tree becomes boxes and text, and a click, a key or a timer becomes
//! an event of the app.
//!
//! What a browser does by itself is done here: a checkbox changes, a text field takes keys, a button sends its form,
//! and a label clicks its field. An app that prevents the default stops that, as in a page.

use crate::look::{INK, QUIET, attr, is_box, is_inline, look};
use crate::rpui::geometry::Edges;
use crate::rpui::widgets::TextEdit;
use crate::rpui::{Context, Div, Element as Shape, Key, KeyEvent, Render, div, rgb, text};
use std::time::{Duration, Instant};
use ui::element::{Element, Node};
use ui_state::events::Event;
use ui_state::runtime::{App, Runtime};

/// What the user did to a field since the app last said what is in it.
struct Field {
    path: Vec<usize>,
    /// What the app's tree said when `edit` or `on` last took it over.
    said: String,
    edit: TextEdit,
    on: bool,
}

pub struct Page<A: App> {
    app: Runtime<A>,
    fields: Vec<Field>,
    began: Instant,
    /// Where the mouse is, for the events that say so.
    pub mouse: (i32, i32),
    /// Whether the app sent itself messages without end. It is stopped then.
    pub ran_away: bool,
}

fn editable(node: &Node) -> bool {
    match node.tag() {
        "textarea" => true,
        "input" => !is_box(node) && !matches!(attr(node, "type"), Some("button" | "submit" | "reset" | "hidden")),
        _ => false,
    }
}

/// What the tree says is in a field.
fn said(node: &Node) -> String {
    if is_box(node) {
        return attr(node, "checked").map(|_| "on".to_owned()).unwrap_or_default();
    }
    if node.tag() == "textarea" {
        return node.children().iter().map(words).collect();
    }
    attr(node, "value").unwrap_or("").to_owned()
}

/// The text of an element, without its tags.
fn words(element: &Element) -> String {
    match element {
        Element::Text(it) => it.clone(),
        Element::Node(node) => node.children().iter().map(words).collect(),
    }
}

fn at<'t>(mut tree: &'t Element, path: &[usize]) -> Option<&'t Node> {
    for &step in path {
        let Element::Node(node) = tree else { return None };
        tree = node.children().get(step)?;
    }
    match tree {
        Element::Node(node) => Some(node),
        Element::Text(_) => None,
    }
}

/// The path of the first node, from the top, that `wanted` holds for.
fn search(tree: &Element, path: &mut Vec<usize>, wanted: &dyn Fn(&Node) -> bool) -> bool {
    let Element::Node(node) = tree else { return false };
    if wanted(node) {
        return true;
    }
    for (i, child) in node.children().iter().enumerate() {
        path.push(i);
        if search(child, path, wanted) {
            return true;
        }
        path.pop();
    }
    false
}

/// The name under which the window keeps the focus and the place of a scrolled element.
fn name_of(node: &Node, path: &[usize]) -> String {
    match attr(node, "id") {
        Some(id) => format!("#{id}"),
        None => path.iter().map(|step| format!("/{step}")).collect(),
    }
}

fn key_name(key: Key, letter: &mut [u8; 4]) -> &str {
    match key {
        Key::Char(it) => it.encode_utf8(letter),
        Key::Backspace => "Backspace",
        Key::Delete => "Delete",
        Key::Enter => "Enter",
        Key::Tab => "Tab",
        Key::Escape => "Escape",
        Key::Left => "ArrowLeft",
        Key::Right => "ArrowRight",
        Key::Up => "ArrowUp",
        Key::Down => "ArrowDown",
        Key::Home => "Home",
        Key::End => "End",
    }
}

impl<A: App + 'static> Page<A> {
    pub fn new(state: A::State) -> Page<A> {
        Page { app: Runtime::new(state), fields: Vec::new(), began: Instant::now(), mouse: (0, 0), ran_away: false }
    }

    pub fn state(&self) -> &A::State {
        self.app.state()
    }

    /// The tree that the window shows.
    pub fn shown(&self) -> &Element {
        self.app.shown()
    }

    /// Runs the timers that are due and the work that can go on. Says how long until there is more to do.
    pub fn tick(&mut self) -> Option<Duration> {
        let now = self.began.elapsed();
        self.ran_away |= self.app.tick(now).is_err() || self.app.resume().is_err();
        self.follow();
        self.app.wait()
    }

    /// Sends an event to a node and then to those around it. Says whether the default action still stands.
    fn send(&mut self, path: &[usize], event: Event<'_>) -> bool {
        self.app.set_now(self.began.elapsed());
        let result = self.app.event_at(path, event);
        self.ran_away |= result.patches.is_err();
        self.follow();
        !result.control.default_prevented() && !self.ran_away
    }

    /// Lets go of what the user did to the fields that the app has changed since, or that are gone.
    fn follow(&mut self) {
        let tree = self.app.shown();
        self.fields.retain(|field| at(tree, &field.path).is_some_and(|node| said(node) == field.said));
    }

    /// What is in a field now, and what the user did to it.
    fn field(&mut self, path: &[usize], node: &Node) -> &mut Field {
        let place = self.fields.iter().position(|field| field.path == path).unwrap_or_else(|| {
            let said = said(node);
            let edit = TextEdit { cursor: said.chars().count(), text: said.clone() };
            self.fields.push(Field { path: path.to_vec(), on: !said.is_empty(), said, edit });
            self.fields.len() - 1
        });
        &mut self.fields[place]
    }

    fn clicked(&mut self, path: &[usize]) {
        let Some(node) = at(self.app.shown(), path).cloned() else { return };
        if attr(&node, "disabled").is_some() {
            return;
        }
        let (x, y) = self.mouse;
        if !self.send(path, Event::Click { x, y }) {
            return;
        }
        match node.tag() {
            "input" if is_box(&node) => {
                let radio = attr(&node, "type") == Some("radio");
                let field = self.field(path, &node);
                if radio && field.on {
                    return;
                }
                field.on = !field.on;
                let value = match (radio, field.on) {
                    (true, _) => attr(&node, "value").unwrap_or("on"),
                    (false, true) => "true",
                    (false, false) => "false",
                };
                self.send(path, Event::Input { value });
            }
            "button" if !matches!(attr(&node, "type"), Some("button" | "reset")) => self.submit(path),
            "input" if attr(&node, "type") == Some("submit") => self.submit(path),
            "label" => {
                let mut target = Vec::new();
                let named = match attr(&node, "for") {
                    Some(id) => search(self.app.shown(), &mut target, &|it| attr(it, "id") == Some(id)),
                    None => {
                        target = path.to_vec();
                        search(&Element::Node(node), &mut target, &|it| it.tag() == "input")
                    }
                };
                // Only a box changes by a click, and a label cannot name another label.
                if named && at(self.app.shown(), &target).is_some_and(is_box) {
                    self.clicked(&target);
                }
            }
            _ => {}
        }
    }

    /// Sends the form around a node, if there is one.
    fn submit(&mut self, path: &[usize]) {
        let tree = self.app.shown();
        let form = (0..path.len()).rev().find(|&end| at(tree, &path[..end]).is_some_and(|node| node.tag() == "form"));
        if let Some(end) = form {
            self.send(&path[..end], Event::Submit);
        }
    }

    fn typed(&mut self, path: &[usize], key: &KeyEvent) {
        let Some(node) = at(self.app.shown(), path).cloned() else { return };
        if !self.send(path, Event::KeyDown { key: key_name(key.key, &mut [0; 4]) }) || key.ctrl {
            return;
        }
        if !editable(&node) {
            if matches!(key.key, Key::Enter | Key::Char(' ')) {
                self.clicked(path);
            }
            return;
        }
        if attr(&node, "disabled").is_some() || attr(&node, "readonly").is_some() {
            return;
        }
        let field = self.field(path, &node);
        let before = field.edit.text.clone();
        if field.edit.apply(key) {
            return self.submit(path);
        }
        let value = field.edit.text.clone();
        if value == before {
            return;
        }
        self.send(path, Event::Input { value: &value });
        // A field of `ui_state::forms` has what the app says, also when the app refused the letter.
        if let Some(node) = at(self.app.shown(), path).filter(|node| attr(node, "data-ui-field").is_some())
            && said(node) != value
        {
            self.fields.retain(|field| field.path != path);
        }
    }

    /// The boxes of the children: those that are in line with each other share a row, and the others have their own.
    fn flow(&mut self, node: &Node, path: &mut Vec<usize>, cx: &Context) -> Vec<Shape<Page<A>>> {
        let mut out: Vec<Shape<Page<A>>> = Vec::new();
        let mut line: Vec<Shape<Page<A>>> = Vec::new();
        let close = |line: &mut Vec<Shape<Page<A>>>, out: &mut Vec<Shape<Page<A>>>| match line.len() {
            0 => {}
            1 => out.append(line),
            _ => out.push(Shape::Div(div().flex_row().items_center().children(line.drain(..)))),
        };
        for (i, child) in node.children().iter().enumerate() {
            path.push(i);
            match child {
                Element::Text(it) => {
                    let mut words = String::new();
                    for letter in it.chars() {
                        let space = letter.is_whitespace() && letter != '\u{a0}';
                        match space {
                            true if words.ends_with(' ') || (words.is_empty() && line.is_empty()) => {}
                            true => words.push(' '),
                            false => words.push(letter),
                        }
                    }
                    if !words.is_empty() {
                        line.push(Shape::Text(text(words)));
                    }
                }
                Element::Node(inner) if inner.tag() == "br" => close(&mut line, &mut out),
                Element::Node(inner) => {
                    let in_line = is_inline(inner.tag());
                    if let Some(shape) = self.shape(inner, path, cx) {
                        if !in_line {
                            close(&mut line, &mut out);
                        }
                        line.push(Shape::Div(shape));
                        if !in_line {
                            close(&mut line, &mut out);
                        }
                    }
                }
            }
            path.pop();
        }
        // A space at the end of a line is not seen.
        if line.len() > 1 && matches!(line.last(), Some(Shape::Text(it)) if it.content == " ") {
            line.pop();
        }
        close(&mut line, &mut out);
        out
    }

    fn shape(&mut self, node: &Node, path: &mut Vec<usize>, cx: &Context) -> Option<Div<Page<A>>> {
        let look = look(node);
        if look.hidden {
            return None;
        }
        let name = name_of(node, path);
        let row = look.style.direction == crate::rpui::Direction::Row;
        let mut shape: Div<Page<A>> = div();
        shape.style = look.style;
        if shape.style.overflow_scroll_y {
            shape = shape.id(name.clone());
        }
        let children: Vec<Shape<Page<A>>> = match node.tag() {
            "input" if is_box(node) => {
                let round = attr(node, "type") == Some("radio");
                let on = self.field(path, node).on;
                let mark = div().size(10.0).rounded(if round { 5.0 } else { 2.0 }).bg(rgb(0x0b5cad));
                on.then_some(Shape::Div(mark)).into_iter().collect()
            }
            "input" if !editable(node) => vec![Shape::Text(text(attr(node, "value").unwrap_or("Submit")))],
            "input" | "textarea" => self.edited(node, path, cx.is_focused(&name)),
            "select" => {
                let options = || node.children().iter().filter_map(|it| match it {
                    Element::Node(it) if it.tag() == "option" => Some(it),
                    _ => None,
                });
                let chosen = options().find(|it| attr(it, "selected").is_some()).or_else(|| options().next());
                chosen.map(|it| Shape::Text(text(it.children().iter().map(words).collect::<String>()))).into_iter().collect()
            }
            "img" => vec![Shape::Text(text(attr(node, "alt").unwrap_or("")).color(rgb(QUIET)))],
            "ul" | "ol" => self.list(node, path, cx),
            // In a row each child has its own box, as in a flex container.
            _ if row && node.tag() != "button" => {
                let mut all = Vec::new();
                for (i, child) in node.children().iter().enumerate() {
                    path.push(i);
                    match child {
                        Element::Text(it) if !it.trim().is_empty() => all.push(Shape::Text(text(it.trim()))),
                        Element::Text(_) => {}
                        Element::Node(inner) => all.extend(self.shape(inner, path, cx).map(Shape::Div)),
                    }
                    path.pop();
                }
                all
            }
            _ => self.flow(node, path, cx),
        };
        shape.children = children;

        let off = attr(node, "disabled").is_some();
        let pressed = matches!(node.tag(), "button" | "label") || (node.tag() == "input" && !editable(node));
        if !off && (pressed || attr(node, "data-on-click").is_some()) {
            let own = path.clone();
            shape = shape.on_click(move |page: &mut Page<A>| page.clicked(&own));
        }
        let takes_keys = matches!(node.tag(), "button" | "input" | "textarea") || attr(node, "tabindex").is_some();
        if !off && takes_keys {
            shape = shape.id(name).focusable();
        }
        if !off && (takes_keys || attr(node, "data-on-keydown").is_some()) {
            let own = path.clone();
            shape = shape.on_key(move |page: &mut Page<A>, key: &KeyEvent| page.typed(&own, key));
        }
        let Edges { top, right, bottom, left } = look.margin;
        if top + right + bottom + left > 0.0 {
            let mut around = div().child(shape);
            around.style.padding = look.margin;
            return Some(around);
        }
        Some(shape)
    }

    /// The text of a field, with the cursor when it has the focus.
    fn edited(&mut self, node: &Node, path: &[usize], focused: bool) -> Vec<Shape<Page<A>>> {
        let hidden = attr(node, "type") == Some("password");
        let edit = &self.field(path, node).edit;
        let seen: Vec<char> = edit.text.chars().map(|it| if hidden { '\u{2022}' } else { it }).collect();
        let (before, after) = seen.split_at(edit.cursor.min(seen.len()));
        let mut all = Vec::new();
        if !before.is_empty() {
            all.push(Shape::Text(text(before.iter().collect::<String>())));
        }
        if focused {
            all.push(Shape::Div(div().w(1.0).h(18.0).bg(rgb(INK)).flex_shrink_0()));
        }
        if !after.is_empty() {
            all.push(Shape::Text(text(after.iter().collect::<String>())));
        }
        if seen.is_empty() {
            // An empty field is as high as one with text.
            let hint = attr(node, "placeholder").filter(|it| !it.is_empty()).unwrap_or(" ");
            all.push(Shape::Text(text(hint).color(rgb(QUIET))));
        }
        all
    }

    fn list(&mut self, node: &Node, path: &mut Vec<usize>, cx: &Context) -> Vec<Shape<Page<A>>> {
        let mut all = Vec::new();
        for (i, child) in node.children().iter().enumerate() {
            let Element::Node(item) = child else { continue };
            path.push(i);
            if let Some(shape) = self.shape(item, path, cx) {
                let mark = if node.tag() == "ol" { format!("{}.", all.len() + 1) } else { "\u{2022}".to_owned() };
                all.push(Shape::Div(div().flex_row().gap(8.0).child(text(mark)).child(shape.flex_1())));
            }
            path.pop();
        }
        all
    }
}

impl<A: App + 'static> Render for Page<A> {
    fn render(&mut self, cx: &Context) -> Div<Page<A>> {
        let root = div().p(16.0).gap(8.0).items_start().text_color(rgb(INK)).id("page").overflow_y_scroll();
        // The tree stands in a list of its own, so that a text or an inline element at the top is laid out as others.
        let page = self.app.shown().clone();
        let (shape, wide) = match &page {
            Element::Text(it) => (Some(Shape::Text(text(it.as_str()))), false),
            Element::Node(node) => (self.shape(node, &mut Vec::new(), cx).map(Shape::Div), !is_inline(node.tag())),
        };
        let root = if wide { root.items_stretch() } else { root };
        root.children(shape)
    }
}
