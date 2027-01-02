// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! A page whose app runs in this program. A click travels over a WebSocket, the program changes its state, and what
//! changed in the view travels back. The browser gets two small scripts, and nothing of the app.
//!
//! Usage: live_counter [ADDRESS]
//! The address is 127.0.0.1:8080 if none is given. With port 0 the system chooses one, and the first line that
//! this prints says which. Each browser has a count of its own, which outlives a connection that drops.
//!
//! The app is `Counter`: its state, what a message does to it, and its view. The rest of the file serves it.

use http::response::Response;
use http::router::Router;
use server::{Call, Handler};
use std::error::Error;
use std::net::TcpListener;
use std::sync::Arc;
use ui::element::{Element, Node};
use ui_live::Live;
use ui_state::runtime::{App, Outbox};

const PAGE: &str = r#"<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width">
<title>A counter on the server</title>
<div id="app"></div>
<script type="module">
  import {connect} from "/live.js";
  connect(document.getElementById("app"), `ws://${location.host}/live`);
</script>
"#;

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
    }

    fn view(count: &u32) -> Element {
        let button = |name: &str, text: &str| -> Option<Element> {
            let node = Node::new("button").ok()?.attr("data-on-click", name).ok()?;
            Some(Element::node(node.child(Element::text(text)).ok()?))
        };
        let view = || {
            let shown = Node::new("output").ok()?.child(Element::text(&count.to_string())).ok()?;
            let all = Node::new("p").ok()?.child(button("take", "One less")?).ok()?;
            let all = all.child(Element::node(shown)).ok()?.child(button("add", "One more")?).ok()?;
            Some(Element::node(all))
        };
        view().unwrap_or_else(|| Element::text("this view could not be made"))
    }

    fn message(name: &str) -> Option<Message> {
        match name {
            "add" => Some(Message::Add),
            "take" => Some(Message::Take),
            _ => None,
        }
    }
}

fn file(kind: &'static str, text: &'static str) -> Handler {
    Box::new(move |_: &Call| match Response::new(200).header("Content-Type", kind) {
        Ok(mut response) => {
            response.body = text.as_bytes().to_vec();
            response
        }
        Err(_) => Response::new(500),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let address = std::env::args().nth(1).unwrap_or_else(|| "127.0.0.1:8080".into());
    let live = Arc::new(Live::<Counter>::new(|| 0));
    let router = Router::new()
        .route("GET", "/", file("text/html; charset=utf-8", PAGE))
        .route("GET", "/live.js", file("text/javascript", ui_live::CLIENT))
        .route("GET", "/ui.js", file("text/javascript", ui_live::UI))
        .route("GET", "/live", live.handler());
    let listener = TcpListener::bind(&address)?;
    println!("http://{}/", listener.local_addr()?);
    server::serve(listener, router)?;
    Ok(())
}
