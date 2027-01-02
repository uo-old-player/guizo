// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! A window on Linux for an app of `ui-state`. The same `App` that a server sends to a browser, or that runs in one,
//! runs in the program itself, and its tree is laid out and painted here.
//!
//! Nothing foreign is called: the layout and the painting are RPUI's, in `rpui`, the letters come from a font of the
//! computer (`font.rs`), and `x11.rs` speaks to the screen's server over its socket.
//!
//! It is not a browser. `look.rs` says which part of HTML and CSS it knows.

mod bits;
mod font;
mod look;
mod page;
mod raster_line;
pub mod rpui;
#[cfg(unix)]
pub mod x11;

pub use page::Page;
pub use rpui::Fonts;
use rpui::{Window, rgb};
use ui_state::runtime::App;

/// An app in a window of this size that is not on a screen yet, or never will be, as in a test: `place_of` finds a
/// text, `click` clicks there, and `draw` paints.
pub fn window<A: App + 'static>(state: A::State, (width, height): (usize, usize), fonts: Fonts) -> Window<Page<A>> {
    Window::new(Page::new(state), width.clamp(1, 16384), height.clamp(1, 16384), rgb(0xffffff), fonts)
}

/// Opens a window, runs the app in it, and returns when the user closes it or presses Ctrl+Q.
#[cfg(unix)]
pub fn run<A: App + 'static>(title: &str, size: (usize, usize), state: A::State) -> std::io::Result<()> {
    let x = x11::Connection::open()?;
    show(x, title, window::<A>(state, size, Fonts::of_the_computer()))
}

/// Shows a window on this connection until it is closed.
#[cfg(unix)]
pub fn show<A: App + 'static>(mut x: x11::Connection, title: &str, mut window: Window<Page<A>>) -> std::io::Result<()> {
    use rpui::num::{ceil_i32, floor_i32};
    use rpui::{Key, point};
    use x11::Event;

    let id = x.create_window(window.width as u16, window.height as u16, title)?;
    loop {
        let wait = window.view.tick();
        if window.view.ran_away {
            return Err(std::io::Error::other("the app sends itself messages without end"));
        }
        let mut event = x.next_event(wait)?;
        let mut exposed = false;
        // A mouse that moves sends more events than there are frames, so all that came are taken at once.
        for _ in 0..256 {
            match event {
                None => break,
                Some(Event::Close) => return Ok(()),
                Some(Event::Expose) => exposed = true,
                Some(Event::Press { button, x, y }) => {
                    let at = point(x as f32, y as f32);
                    window.view.mouse = (x as i32, y as i32);
                    match button {
                        1 => {
                            window.click(at);
                        }
                        4 => window.scroll(at, -48.0),
                        5 => window.scroll(at, 48.0),
                        _ => {}
                    }
                }
                Some(Event::Motion { x, y }) => window.mouse_move(point(x as f32, y as f32)),
                Some(Event::Leave) => window.mouse_move(point(-1.0, -1.0)),
                Some(Event::Key { code, state }) => {
                    if let Some(key) = x.key_of(code, state) {
                        if key.ctrl && matches!(key.key, Key::Char('q' | 'Q')) {
                            return Ok(());
                        }
                        window.key(key);
                    }
                }
                Some(Event::Resize { width, height }) => window.resize(width.max(1) as usize, height.max(1) as usize),
                Some(Event::Other) => {}
            }
            event = x.next_event(Some(std::time::Duration::from_millis(1)))?;
        }
        // An expose repaints everything. Otherwise only what changed goes to the screen.
        if exposed {
            window.redraw();
        } else {
            window.draw();
        }
        let (width, height) = (window.width as i32, window.height as i32);
        for region in &window.damage {
            let (left, top) = (floor_i32(region.left()).clamp(0, width), floor_i32(region.top()).clamp(0, height));
            let (right, bottom) = (ceil_i32(region.right()).clamp(0, width), ceil_i32(region.bottom()).clamp(0, height));
            x.put_image(id, window.draw_cached(), (left as usize, top as usize, right as usize, bottom as usize))?;
        }
    }
}

#[cfg(all(test, unix))]
mod tests;
