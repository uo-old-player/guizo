// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The counter in a window of Linux. It says on its output what the count is after each click.
//!
//! Usage: counter_window [START]
//! `guizo/ci/stack-window.sh` opens it on a screen that is not real, and clicks on its buttons.

use std::error::Error;
use ui::element::{Element, Node};
use ui_state::runtime::{App, Outbox};

struct Counter;

enum Message {
    Add,
    Take,
}

impl App for Counter {
    type State = u32;
    type Msg = Message;

    fn update(count: &mut u32, message: Message, _: &mut Outbox<Message>) {
        *count = match message {
            Message::Add => count.saturating_add(1),
            Message::Take => count.saturating_sub(1),
        };
        println!("{count}");
    }

    fn view(count: &u32) -> Element {
        let node = |tag: &str, attrs: &[(&str, &str)], children: Vec<Element>| {
            let start = Node::new(tag).unwrap();
            let node = attrs.iter().fold(start, |node, (name, value)| node.attr(name, value).unwrap());
            Element::node(node.with_children(children).unwrap())
        };
        let button = |name: &str, colour: &str, text: &str| {
            let class = format!("{colour} text-white");
            node("button", &[("data-on-click", name), ("class", &class)], vec![Element::text(text)])
        };
        let shown = node("b", &[], vec![Element::text(&count.to_string())]);
        node("main", &[], vec![
            node("h1", &[], vec![Element::text("A counter in a window")]),
            node("p", &[], vec![Element::text("Clicked "), shown, Element::text(" times")]),
            node("p", &[], vec![button("add", "bg-blue", "One more"), button("take", "bg-red", "One less")]),
        ])
    }

    fn message(name: &str) -> Option<Message> {
        match name {
            "add" => Some(Message::Add),
            "take" => Some(Message::Take),
            _ => None,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let start = match std::env::args().nth(1) {
        Some(it) => it.parse()?,
        None => 0,
    };
    ui_window::run::<Counter>("A counter in a window", (480, 240), start)?;
    Ok(())
}
