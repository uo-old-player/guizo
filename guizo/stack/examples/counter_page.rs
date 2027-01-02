// Copyright 2026 Open Rattle contributors
// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// The app is from Open Rattle (https://github.com/openrattleorg/rattle), stack/ui-web/examples/counter.rt, commit
// 4f36dbef49b2921158e45ac58736b33c6f5cbd3e, under Apache-2.0.
// Modified by the Guizo project: the text of the button, and all from `ui_start` on.

//! A button that counts, as a WebAssembly module that a browser runs. `counter_page.html` is the page, and
//! `guizo/ci/stack-page.sh` builds the module and clicks on the button.

use ui::element::{Element, Node};
use ui_state::runtime::{App, Outbox};

struct Counter;

impl App for Counter {
    type State = u32;
    type Msg = ();

    fn update(count: &mut u32, _: (), _: &mut Outbox<()>) {
        *count = count.saturating_add(1);
    }

    fn view(count: &u32) -> Element {
        let label = Node::new("span").unwrap().child(Element::text(&count.to_string())).unwrap();
        let button = Node::new("button")
            .unwrap()
            .attr("data-on-click", "add")
            .unwrap()
            .child(Element::text("Clicked: "))
            .unwrap()
            .child(Element::node(label))
            .unwrap();
        Element::node(button)
    }

    fn message(name: &str) -> Option<()> {
        (name == "add").then_some(())
    }
}

// What `ui.js` calls. An export takes and gives numbers alone, so the address of the bytes is one here.

pub fn ui_start() -> usize {
    ui_web::start::<Counter>(0)
}

pub fn ui_bytes(length: usize) -> usize {
    ui_web::ui_bytes(length) as usize
}

pub fn ui_event() -> usize {
    ui_web::ui_event()
}

pub fn ui_log() -> usize {
    ui_web::ui_log()
}

pub fn ui_clock(milliseconds: f64) {
    ui_web::ui_clock(milliseconds)
}

pub fn ui_stop() {
    ui_web::ui_stop()
}

/// Refers to what the script calls, since a module has only what this reaches.
pub fn every() -> u8 {
    std::hint::black_box(ui_start as fn() -> usize);
    std::hint::black_box(ui_bytes as fn(usize) -> usize);
    std::hint::black_box(ui_event as fn() -> usize);
    std::hint::black_box(ui_log as fn() -> usize);
    std::hint::black_box(ui_clock as fn(f64));
    std::hint::black_box(ui_stop as fn());
    0
}

/// A module has no `main` that runs. It is here because only a program gets an allocator.
fn main() {}
