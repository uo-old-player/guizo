// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! Apps in a window that is not on a screen, and one that talks to a server of X11 made of a few lines here. The test
//! with a real server is `guizo/ci/window.sh`.

use super::*;
use crate::rpui::{Key, KeyEvent, point};
use crate::x11::{Connection, cookie, parse_display};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use ui::element::{Element, Node};
use ui_state::events::{Control, Event};
use ui_state::runtime::Outbox;

fn node(tag: &str, attrs: &[(&str, &str)], children: Vec<Element>) -> Element {
    let start = Node::new(tag).unwrap();
    let node = attrs.iter().fold(start, |node, (name, value)| node.attr(name, value).unwrap());
    Element::node(node.with_children(children).unwrap())
}

fn words(text: &str) -> Vec<Element> {
    vec![Element::text(text)]
}

/// A counter, a form with a name and a box, and what was sent.
#[derive(Default)]
struct Desk {
    count: u32,
    name: String,
    loud: bool,
    sent: Vec<String>,
}

struct Counter;

impl App for Counter {
    type State = Desk;
    type Msg = String;

    fn update(desk: &mut Desk, msg: String, _: &mut Outbox<String>) {
        match msg.as_str() {
            "add" => desk.count += 1,
            _ => desk.sent.push(msg),
        }
    }

    fn on_event(desk: &mut Desk, name: &str, event: Event<'_>, control: &mut Control, send: &mut Outbox<String>) {
        match (name, event) {
            ("name", Event::Input { value }) => desk.name = value.to_uppercase(),
            ("loud", Event::Input { value }) => desk.loud = value == "true",
            ("send", Event::Submit) => send.send(format!("{} {}", desk.name, desk.loud)),
            ("refuse", _) => control.prevent_default(),
            _ => send.send(name.to_owned()),
        }
    }

    fn view(desk: &Desk) -> Element {
        let checked: &[(&str, &str)] = if desk.loud { &[("checked", "")] } else { &[] };
        let mut boxed = vec![("type", "checkbox"), ("data-on-input", "loud"), ("data-ui-field", "loud")];
        boxed.extend_from_slice(checked);
        let name = [("id", "name"), ("value", desk.name.as_str()), ("data-on-input", "name"), ("data-ui-field", "name")];
        node("main", &[], vec![
            node("h1", &[], words("Desk")),
            node("p", &[], vec![Element::text("Clicked "), node("b", &[], words(&desk.count.to_string())), Element::text(" times")]),
            node("button", &[("data-on-click", "add"), ("class", "bg-blue text-white")], words("Add one")),
            node("button", &[("data-on-click", "add"), ("disabled", "")], words("Not now")),
            node("form", &[("data-on-submit", "send")], vec![
                node("input", &name, vec![]),
                node("label", &[], vec![node("input", &boxed, vec![]), Element::text(" Loud")]),
                node("button", &[], words("Send")),
                node("button", &[("data-on-click", "refuse")], words("Never sent")),
            ]),
            node("ul", &[], desk.sent.iter().map(|it| node("li", &[], words(it))).collect()),
        ])
    }

    fn message(name: &str) -> Option<String> {
        Some(name.to_owned())
    }
}

fn desk() -> Window<Page<Counter>> {
    window::<Counter>(Desk::default(), (640, 480), Fonts::plain())
}

fn click<A: App + 'static>(window: &mut Window<Page<A>>, text: &str) -> bool {
    window.draw();
    let place = window.place_of(text).unwrap_or_else(|| panic!("the window does not show {text:?}"));
    window.click(point(place.left() + 2.0, place.top() + 2.0))
}

fn press<A: App + 'static>(window: &mut Window<Page<A>>, text: &str) {
    for letter in text.chars() {
        window.draw();
        window.key(KeyEvent::plain(Key::Char(letter)));
    }
}

#[test]
fn a_click_on_a_button_changes_what_the_window_shows() {
    let mut window = desk();
    let before = window.draw().pixels.clone();
    assert!(window.place_of("0").is_some() && window.place_of("1").is_none());
    assert!(click(&mut window, "Add one"));
    let after = window.draw().pixels.clone();
    assert_eq!(window.view.state().count, 1);
    assert!(window.place_of("1").is_some() && window.place_of("0").is_none());
    assert_ne!(before, after);
    // What was painted again is what a whole new picture has.
    assert_eq!(after, window.redraw().pixels);
}

#[test]
fn a_disabled_button_does_nothing() {
    let mut window = desk();
    click(&mut window, "Not now");
    assert_eq!(window.view.state().count, 0);
}

#[test]
fn a_field_takes_keys_and_shows_what_the_app_made_of_them() {
    let mut window = desk();
    window.draw();
    // Tab goes to the button and then to the field.
    window.key(KeyEvent::plain(Key::Tab));
    window.draw();
    window.key(KeyEvent::plain(Key::Tab));
    press(&mut window, "ann");
    assert_eq!(window.view.state().name, "ANN");
    window.draw();
    window.key(KeyEvent::plain(Key::Backspace));
    assert_eq!(window.view.state().name, "AN");
    window.draw();
    window.key(KeyEvent::plain(Key::Enter));
    assert_eq!(window.view.state().sent, ["AN false"]);
}

#[test]
fn a_label_changes_its_box_and_a_button_sends_the_form() {
    let mut window = desk();
    click(&mut window, "Loud");
    assert!(window.view.state().loud);
    click(&mut window, "Never sent");
    assert!(window.view.state().sent.is_empty());
    click(&mut window, "Send");
    assert_eq!(window.view.state().sent, [" true"]);
    click(&mut window, "Loud");
    assert!(!window.view.state().loud);
    window.draw();
    assert!(window.place_of("true").is_some());
}

#[test]
fn a_key_presses_the_button_that_has_the_focus() {
    let mut window = desk();
    window.draw();
    window.key(KeyEvent::plain(Key::Tab));
    window.draw();
    window.key(KeyEvent::plain(Key::Char(' ')));
    window.draw();
    window.key(KeyEvent::plain(Key::Enter));
    assert_eq!(window.view.state().count, 2);
}

struct Clock;

impl App for Clock {
    type State = ui_state::timers::Timers;
    type Msg = ();

    fn update(_: &mut Self::State, _: (), _: &mut Outbox<()>) {}

    fn view(_: &Self::State) -> Element {
        Element::text("tick")
    }

    fn message(_: &str) -> Option<()> {
        None
    }

    fn timers(state: &Self::State) -> Option<&ui_state::timers::Timers> {
        Some(state)
    }
}

#[test]
fn an_app_with_no_timer_waits_for_the_user_alone() {
    assert_eq!(window::<Clock>(Default::default(), (80, 40), Fonts::plain()).view.tick(), None);
}

struct Fixed;

impl App for Fixed {
    type State = Element;
    type Msg = ();

    fn update(_: &mut Element, _: (), _: &mut Outbox<()>) {}

    fn view(state: &Element) -> Element {
        state.clone()
    }

    fn message(_: &str) -> Option<()> {
        None
    }
}

/// The colour of a pixel of a tree.
fn pixel(tree: Element, x: usize, y: usize) -> [u8; 3] {
    let mut window = window::<Fixed>(tree, (200, 100), Fonts::plain());
    let canvas = window.draw();
    let at = (y * canvas.width + x) * 3;
    [canvas.pixels[at], canvas.pixels[at + 1], canvas.pixels[at + 2]]
}

#[test]
fn styles_and_utility_classes_paint() {
    let block = |attrs: &[(&str, &str)]| node("div", attrs, vec![]);
    assert_eq!(pixel(block(&[("style", "background: #0a0; height: 2rem")]), 100, 30), [0, 170, 0]);
    assert_eq!(pixel(block(&[("class", "h-8 bg-red")]), 100, 30), [0xdc, 0x26, 0x26]);
    assert_eq!(pixel(block(&[("class", "h-8 bg-red"), ("style", "margin-left: 100px")]), 100, 30), [255, 255, 255]);
    assert_eq!(pixel(block(&[("class", "h-8 bg-red hidden")]), 100, 30), [255, 255, 255]);
    // What no browser would take changes nothing.
    assert_eq!(pixel(block(&[("style", "height: -3px; background: #12; width: 1e99px; :;;")]), 100, 30), [255, 255, 255]);
}

#[test]
fn the_mouse_changes_a_button_and_not_the_colour_that_the_app_gave_it() {
    let under = |attrs: &[(&str, &str)]| {
        let mut window = window::<Fixed>(node("button", attrs, words("Go")), (200, 100), Fonts::plain());
        let place = |window: &mut Window<Page<Fixed>>| window.place_of("Go").unwrap();
        let before = window.draw().pixels.clone();
        let it = place(&mut window);
        window.mouse_move(point(it.left() + 2.0, it.top() + 2.0));
        let during = window.draw().pixels.clone();
        window.mouse_move(point(-1.0, -1.0));
        assert_eq!(before, window.draw().pixels);
        before != during
    };
    assert!(under(&[]));
    assert!(!under(&[("class", "bg-blue text-white")]));
    assert!(!under(&[("style", "background: #00f")]));
    assert!(under(&[("class", "bg-blue hover:bg-red")]));
    assert!(!under(&[("disabled", "")]));
}

/// A font with one letter, `A`, which is a square, and an empty glyph for all others.
fn small_font() -> Vec<u8> {
    let words = |all: &[u16]| all.iter().flat_map(|it| it.to_be_bytes()).collect::<Vec<u8>>();
    let mut head = vec![0u8; 54];
    head[18..20].copy_from_slice(&1000u16.to_be_bytes());
    let mut hhea = vec![0u8; 36];
    hhea[4..6].copy_from_slice(&800i16.to_be_bytes());
    hhea[6..8].copy_from_slice(&(-200i16).to_be_bytes());
    hhea[34..36].copy_from_slice(&2u16.to_be_bytes());
    // One contour of four points, from (0, 0) to (500, 500): each step is a word, and each point is on the line.
    let mut glyf = words(&[1, 0, 0, 500, 500, 3, 0]);
    glyf.extend([1, 1, 1, 1]);
    glyf.extend(words(&[0, 0, 500, 0, 0, 500, 0, 0u16.wrapping_sub(500)]));
    let cmap = words(&[0, 1, 3, 1, 0, 12, 4, 32, 0, 4, 0, 0, 0, 65, 0xffff, 0, 65, 0xffff, 0u16.wrapping_sub(64), 1, 0, 0]);
    let tables: [(&[u8; 4], Vec<u8>); 6] = [
        (b"cmap", cmap),
        (b"glyf", glyf.clone()),
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", words(&[600, 0, 600, 0])),
        (b"loca", words(&[0, 0, glyf.len() as u16 / 2])),
    ];
    let mut file = words(&[1, 0, 6, 0, 0, 0]);
    let mut at = 12 + 16 * tables.len();
    for (name, table) in &tables {
        file.extend_from_slice(*name);
        for number in [0, at as u32, table.len() as u32] {
            file.extend(number.to_be_bytes());
        }
        at += table.len();
    }
    for (_, table) in &tables {
        file.extend(table);
    }
    file
}

#[test]
fn a_font_of_the_computer_is_read() {
    let font = small_font();
    let fonts = Fonts::read(&font, &font).unwrap();
    let face = fonts.face(fonts.select(20.0, rpui::FontWeight::Regular));
    let letter = face.glyph('A');
    assert_eq!((letter.width, letter.height, letter.left, letter.top, letter.advance), (10, 10, 0, 6, 48));
    assert!(fonts.coverage[letter.offset..letter.offset + 100].iter().all(|it| *it == 255));
    assert_eq!(face.glyph('B').width, 0);
    assert_eq!(face.width_of("AAA"), 36.0);
}

#[test]
fn a_broken_font_is_refused_or_has_empty_letters() {
    let font = small_font();
    for end in 0..font.len() {
        let _ = Fonts::read(&font[..end], &font[..end]);
    }
    for at in 0..font.len() {
        for value in [0, 0x7f, 0xff] {
            let mut other = font.clone();
            other[at] = value;
            let _ = Fonts::read(&other, &other);
        }
    }
}

#[test]
fn the_cookie_and_the_display_are_read() {
    assert_eq!(parse_display(":1"), Some(("", 1)));
    assert_eq!(parse_display("unix:0.0"), Some(("", 0)));
    assert_eq!(parse_display("far:12.1"), Some(("far", 12)));
    assert_eq!(parse_display("wayland-0"), None);
    let mut file = Vec::new();
    for (display, secret) in [("7", [1u8; 16]), ("8", [2; 16])] {
        file.extend([1, 0]);
        for field in [b"host".as_slice(), display.as_bytes(), b"MIT-MAGIC-COOKIE-1", &secret] {
            file.extend((field.len() as u16).to_be_bytes());
            file.extend(field);
        }
    }
    assert_eq!(cookie(&file, 7), Some(vec![1; 16]));
    assert_eq!(cookie(&file, 8), Some(vec![2; 16]));
    assert_eq!(cookie(&file, 9), None);
    for end in 0..file.len() {
        cookie(&file[..end], 8);
    }
}

/// The server's side of a talk: it lets the program in, answers what it asks, and says that the mouse was pressed at
/// each of these places, each time after a picture, and that the window was then closed. It gives back the pictures that it was sent.
fn serve(mut wire: UnixStream, presses: Vec<(i16, i16)>) -> usize {
    let mut hello = [0u8; 12];
    wire.read_exact(&mut hello).unwrap();
    assert_eq!(hello[..4], [b'l', 0, 11, 0]);
    let mut setup = vec![0u8; 72];
    setup[4..8].copy_from_slice(&0x0040_0000u32.to_le_bytes());
    setup[8..12].copy_from_slice(&0x001f_ffffu32.to_le_bytes());
    setup[18..20].copy_from_slice(&4096u16.to_le_bytes()); // The longest request, 16 KiB.
    (setup[26], setup[27]) = (8, 9); // The first and the last key.
    setup[32..36].copy_from_slice(&77u32.to_le_bytes());
    setup[32 + 38] = 24;
    wire.write_all(&[1, 0, 11, 0, 0, 0, 18, 0]).unwrap();
    wire.write_all(&setup).unwrap();

    let (mut atoms, mut pictures, mut closed, mut presses) = (0u32, 0, false, presses.into_iter());
    let mut head = [0u8; 4];
    while wire.read_exact(&mut head).is_ok() {
        let mut rest = vec![0u8; u16::from_le_bytes([head[2], head[3]]) as usize * 4 - 4];
        wire.read_exact(&mut rest).unwrap();
        let mut answer = [0u8; 32];
        answer[0] = 1;
        match head[0] {
            16 => {
                atoms += 1;
                answer[8..12].copy_from_slice(&(100 + atoms).to_le_bytes());
                wire.write_all(&answer).unwrap();
            }
            101 => {
                answer[1] = 1;
                answer[4..8].copy_from_slice(&2u32.to_le_bytes());
                wire.write_all(&answer).unwrap();
                wire.write_all(&[b'a', 0, 0, 0, b'b', 0, 0, 0]).unwrap();
            }
            8 => {
                // Half of an event, and the rest a moment later: a wait that ends in between loses nothing.
                answer[0] = 12;
                wire.write_all(&answer[..10]).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(20));
                wire.write_all(&answer[10..]).unwrap();
            }
            72 => {
                pictures += 1;
                // The first picture has 80 strips. Each one after it answers a click, and the last thing is to close.
                if pictures < 80 || closed {
                    continue;
                }
                let mut event = [0u8; 32];
                if let Some((x, y)) = presses.next() {
                    (event[0], event[1]) = (4, 1);
                    event[24..26].copy_from_slice(&x.to_le_bytes());
                    event[26..28].copy_from_slice(&y.to_le_bytes());
                } else {
                    closed = true;
                    event[0] = 33;
                    event[12..16].copy_from_slice(&102u32.to_le_bytes()); // The second atom that was asked for.
                }
                wire.write_all(&event).unwrap();
            }
            _ => {}
        }
    }
    pictures
}

#[test]
fn a_window_paints_on_a_server_and_hears_a_click() {
    let mut window = desk();
    let place = window.place_of("Add one").unwrap();
    let at = (place.left() as i16 + 2, place.top() as i16 + 2);
    let (ours, theirs) = UnixStream::pair().unwrap();
    let server = std::thread::spawn(move || serve(theirs, vec![at, at]));
    let clicks = std::rc::Rc::new(std::cell::Cell::new(0));
    show(Connection::over(ours, b"").unwrap(), "Desk", self::window::<Told>(clicks.clone(), (640, 480), Fonts::plain())).unwrap();
    let pictures = server.join().unwrap();
    assert_eq!(clicks.get(), 2);
    // 640 by 480 pixels do not fit in one request here, so the first picture alone has 80 strips.
    assert!(pictures >= 82, "{pictures} pictures");
}

/// The desk again, with its count outside of the window, which `show` keeps.
struct Told;

impl App for Told {
    type State = std::rc::Rc<std::cell::Cell<u32>>;
    type Msg = String;

    fn update(count: &mut Self::State, msg: String, _: &mut Outbox<String>) {
        if msg == "add" {
            count.set(count.get() + 1);
        }
    }

    fn view(count: &Self::State) -> Element {
        Counter::view(&Desk { count: count.get(), ..Desk::default() })
    }

    fn message(name: &str) -> Option<String> {
        Some(name.to_owned())
    }
}

#[test]
fn a_server_that_refuses_says_why() {
    let (ours, mut theirs) = UnixStream::pair().unwrap();
    theirs.write_all(b"\x00\x05\x0b\x00\x00\x00\x02\x00Sorry\x00\x00\x00").unwrap();
    let error = Connection::over(ours, b"").err().unwrap();
    assert!(error.to_string().contains("Sorry"), "{error}");
}
