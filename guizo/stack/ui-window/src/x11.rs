// Copyright 2026 the RPUI authors
// SPDX-License-Identifier: Apache-2.0
//
// From RPUI (https://github.com/avias8/rpui), crates/rpui_x11/src/lib.rt, commit
// ae40c408f9b067586773701397634d4dff2b9502, under Apache-2.0.
// Modified by the Guizo project: it goes to the server by its socket and not only over TCP, with the cookie of the
// user, a failure is an error and not a panic, a wait can end, the close button ends the program, the title and the
// keys are Unicode, and the loop is in `lib.rs`.

//! A window on an X11 server, spoken to in the protocol of X11 itself: no Xlib, no XCB, no foreign code. On Wayland
//! it goes through Xwayland, which has the same socket.

use crate::rpui::raster::Canvas;
use crate::rpui::{Key, KeyEvent};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

enum Wire {
    Unix(UnixStream),
    Tcp(TcpStream),
}

impl Wire {
    fn read(&mut self, bytes: &mut [u8]) -> Result<usize> {
        match self {
            Wire::Unix(it) => it.read(bytes),
            Wire::Tcp(it) => it.read(bytes),
        }
    }

    fn write_all(&mut self, bytes: &[u8]) -> Result<()> {
        match self {
            Wire::Unix(it) => it.write_all(bytes),
            Wire::Tcp(it) => it.write_all(bytes),
        }
    }

    fn wait_at_most(&self, time: Option<Duration>) -> Result<()> {
        match self {
            Wire::Unix(it) => it.set_read_timeout(time),
            Wire::Tcp(it) => it.set_read_timeout(time),
        }
    }
}

fn broken(what: &str) -> Error {
    Error::new(ErrorKind::InvalidData, format!("the X server {what}"))
}

pub struct Connection {
    wire: Wire,
    /// What came and is not a whole message yet.
    came: Vec<u8>,
    /// Events that came before an answer.
    early: Vec<[u8; 32]>,
    next_id: u32,
    id_mask: u32,
    root: u32,
    max_request_bytes: usize,
    /// The keyboard map: keysyms_per_code keysyms for each key code from
    /// min_keycode, unshifted first.
    min_keycode: u8,
    keysyms_per_code: usize,
    keysyms: Vec<u32>,
    /// The atom of the message that the close button sends.
    close: u32,
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    bytes[at] as u16 | (bytes[at + 1] as u16) << 8
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u16_at(bytes, at) as u32 | (u16_at(bytes, at + 2) as u32) << 16
}

fn i16_at(bytes: &[u8], at: usize) -> i16 {
    u16_at(bytes, at) as i16
}

/// A request being written, little-endian.
struct Request {
    bytes: Vec<u8>,
}

impl Request {
    fn new(opcode: u8, detail: u8) -> Request {
        Request { bytes: vec![opcode, detail, 0, 0] }
    }

    fn u8(mut self, v: u8) -> Request {
        self.bytes.push(v);
        self
    }

    fn u16(mut self, v: u16) -> Request {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    fn u32(mut self, v: u32) -> Request {
        self.bytes.extend_from_slice(&v.to_le_bytes());
        self
    }

    fn data(mut self, data: &[u8]) -> Request {
        self.bytes.extend_from_slice(data);
        while self.bytes.len() % 4 != 0 {
            self.bytes.push(0);
        }
        self
    }

    /// Fills in the length, in four-byte units.
    fn finish(mut self) -> Vec<u8> {
        let units = self.bytes.len() / 4;
        self.bytes[2] = units as u8;
        self.bytes[3] = (units >> 8) as u8;
        self.bytes
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Expose,
    /// A mouse button: 1 is the left one, 2 the middle, 3 the right, and
    /// 4 and 5 are the wheel.
    Press { button: u8, x: i16, y: i16 },
    Motion { x: i16, y: i16 },
    /// The mouse left the window.
    Leave,
    Key { code: u8, state: u16 },
    Resize { width: u16, height: u16 },
    Close,
    Other,
}

const EXPOSURE: u32 = 0x8000;
const BUTTON_PRESS: u32 = 0x4;
const POINTER_MOTION: u32 = 0x40;
const LEAVE_WINDOW: u32 = 0x20;
const KEY_PRESS: u32 = 0x1;
const STRUCTURE_NOTIFY: u32 = 0x20000;

/// `host:number.screen` as the host, which is empty for this computer, and the number.
pub fn parse_display(display: &str) -> Option<(&str, u16)> {
    let (host, rest) = display.rsplit_once(':')?;
    let number = rest.split('.').next()?.parse().ok()?;
    Some((if host == "unix" { "" } else { host }, number))
}

/// The cookie for a display in a file of `xauth`: the last entry that is for this number, or for every one. The host
/// is not looked at, since a wrong cookie is refused and does no harm.
pub fn cookie(file: &[u8], number: u16) -> Option<Vec<u8>> {
    let mut at = 0;
    let mut found = None;
    let field = |at: &mut usize| {
        let length = u16::from_be_bytes([*file.get(*at)?, *file.get(*at + 1)?]) as usize;
        let field = file.get(*at + 2..*at + 2 + length)?;
        *at += 2 + length;
        Some(field)
    };
    while at < file.len() {
        at += 2; // The kind of address.
        let entry = (|| Some((field(&mut at)?, field(&mut at)?, field(&mut at)?, field(&mut at)?)))();
        let Some((_, display, name, data)) = entry else { break };
        if name == b"MIT-MAGIC-COOKIE-1" && (display.is_empty() || display == number.to_string().as_bytes()) {
            found = Some(data.to_vec());
        }
    }
    found
}

fn users_cookie(number: u16) -> Option<Vec<u8>> {
    let file = std::env::var_os("XAUTHORITY")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".Xauthority")))?;
    cookie(&std::fs::read(file).ok()?, number)
}

impl Connection {
    /// Connects to the display named by `$DISPLAY`, such as `:1`.
    pub fn open() -> Result<Connection> {
        let none = || Error::new(ErrorKind::NotFound, "DISPLAY names no screen");
        let display = std::env::var("DISPLAY").map_err(|_| none())?;
        let (host, number) = parse_display(&display).ok_or_else(none)?;
        let cookie = users_cookie(number).unwrap_or_default();
        if host.is_empty() {
            let wire = UnixStream::connect(format!("/tmp/.X11-unix/X{number}"))?;
            return Connection::over(wire, &cookie);
        }
        let port = number.checked_add(6000).ok_or_else(none)?;
        Connection::greet(Wire::Tcp(TcpStream::connect((host, port))?), &cookie)
    }

    /// Talks to the server at the other end of a socket.
    pub fn over(wire: UnixStream, cookie: &[u8]) -> Result<Connection> {
        Connection::greet(Wire::Unix(wire), cookie)
    }

    fn greet(mut wire: Wire, cookie: &[u8]) -> Result<Connection> {
        let name: &[u8] = if cookie.is_empty() { b"" } else { b"MIT-MAGIC-COOKIE-1" };
        let hello = Request { bytes: vec![b'l', 0, 11, 0, 0, 0] };
        let hello = hello.u16(name.len() as u16).u16(cookie.len() as u16).u16(0).data(name).data(cookie);
        wire.write_all(&hello.bytes)?;

        let mut x = Connection {
            wire,
            came: Vec::new(),
            early: Vec::new(),
            next_id: 0,
            id_mask: 0,
            root: 0,
            max_request_bytes: 0,
            min_keycode: 0,
            keysyms_per_code: 0,
            keysyms: Vec::new(),
            close: 0,
        };
        let head = x.exactly(8)?;
        let setup = x.exactly(u16_at(&head, 6) as usize * 4)?;
        if head[0] != 1 {
            let why = String::from_utf8_lossy(&setup[..(head[1] as usize).min(setup.len())]).trim().to_owned();
            return Err(Error::new(ErrorKind::PermissionDenied, format!("the X server refused the program: {why}")));
        }
        if setup.len() < 32 {
            return Err(broken("said too little of itself"));
        }
        x.next_id = u32_at(&setup, 4);
        x.id_mask = u32_at(&setup, 8);
        let vendor_len = u16_at(&setup, 16) as usize;
        x.max_request_bytes = u16_at(&setup, 18) as usize * 4;
        let formats = setup[21] as usize;
        let screen = 32 + vendor_len.div_ceil(4) * 4 + formats * 8;
        if setup.len() < screen + 40 {
            return Err(broken("has no screen"));
        }
        // Pixels go as four bytes each, blue first, which is how a screen of this depth has them.
        if setup[22] != 0 || setup[screen + 38] != 24 {
            return Err(Error::new(ErrorKind::Unsupported, "the screen does not have 24 bits for a colour"));
        }
        x.root = u32_at(&setup, screen);
        x.min_keycode = setup[26];
        let max_keycode = setup[27];
        if max_keycode < x.min_keycode {
            return Err(broken("has no keys"));
        }

        // GetKeyboardMapping
        let count = (max_keycode - x.min_keycode).saturating_add(1);
        x.send(Request::new(101, 0).u8(x.min_keycode).u8(count).u16(0))?;
        let (head, raw) = x.answer()?;
        x.keysyms_per_code = head[1] as usize;
        x.keysyms = raw.chunks_exact(4).map(|it| u32_at(it, 0)).collect();
        Ok(x)
    }

    /// Reads until this many bytes are there.
    fn exactly(&mut self, count: usize) -> Result<Vec<u8>> {
        while self.came.len() < count {
            self.more()?;
        }
        let rest = self.came.split_off(count);
        Ok(std::mem::replace(&mut self.came, rest))
    }

    fn more(&mut self) -> Result<()> {
        let mut bytes = [0u8; 4096];
        match self.wire.read(&mut bytes) {
            Ok(0) => Err(Error::new(ErrorKind::UnexpectedEof, "the X server is gone")),
            Ok(count) => {
                self.came.extend_from_slice(&bytes[..count]);
                Ok(())
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// The answer to the last request, with what follows it. Events that come first are kept.
    fn answer(&mut self) -> Result<([u8; 32], Vec<u8>)> {
        loop {
            let mut head = [0u8; 32];
            head.copy_from_slice(&self.exactly(32)?);
            match head[0] {
                0 => return Err(broken("refused a request")),
                1 => {
                    let rest = self.exactly(u32_at(&head, 4) as usize * 4)?;
                    return Ok((head, rest));
                }
                _ => self.early.push(head),
            }
        }
    }

    /// The key that a key code makes, with the modifiers in `state`.
    pub fn key_of(&self, code: u8, state: u16) -> Option<KeyEvent> {
        let (shift, lock, ctrl) = (state & 1 != 0, state & 2 != 0, state & 4 != 0);
        let base = code.checked_sub(self.min_keycode)? as usize * self.keysyms_per_code;
        let column = |i: usize| if i < self.keysyms_per_code { self.keysyms.get(base + i).copied().unwrap_or(0) } else { 0 };
        // AltGr chooses the third and the fourth sign of a key, which stand in the fifth and the sixth column.
        let first = if state & 0x80 != 0 && column(4) != 0 { 4 } else { 0 };
        let (plain, shifted) = (column(first), column(first + 1));
        let sym = if shift && shifted != 0 { shifted } else { plain };
        let key = match sym {
            0x20..=0x7e | 0xa0..=0xff => Key::Char(char::from(sym as u8)),
            0x0100_0100..=0x0110_ffff => Key::Char(char::from_u32(sym - 0x0100_0000)?),
            0xffaa..=0xffb9 => Key::Char(char::from((sym - 0xff80) as u8)), // The number pad.
            0xff08 => Key::Backspace,
            0xff09 | 0xfe20 => Key::Tab,
            0xff0d | 0xff8d => Key::Enter,
            0xff1b => Key::Escape,
            0xff50 => Key::Home,
            0xff51 => Key::Left,
            0xff52 => Key::Up,
            0xff53 => Key::Right,
            0xff54 => Key::Down,
            0xff57 => Key::End,
            0xffff => Key::Delete,
            _ => return None,
        };
        let key = match key {
            // With Caps Lock a letter is large, and with Shift too it is small again.
            Key::Char(it) if lock && it.is_alphabetic() => {
                Key::Char(if shift { it.to_lowercase().next()? } else { it.to_uppercase().next()? })
            }
            other => other,
        };
        Some(KeyEvent { key, shift, ctrl })
    }

    fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = (self.next_id & !self.id_mask) | (self.next_id.wrapping_add(1) & self.id_mask);
        id
    }

    fn send(&mut self, request: Request) -> Result<()> {
        self.wire.write_all(&request.finish())
    }

    /// InternAtom: the number that the server has for a name.
    fn atom(&mut self, name: &str) -> Result<u32> {
        self.send(Request::new(16, 0).u16(name.len() as u16).u16(0).data(name.as_bytes()))?;
        Ok(u32_at(&self.answer()?.0, 8))
    }

    /// Creates and maps a window, and returns it with a graphics context.
    pub fn create_window(&mut self, width: u16, height: u16, title: &str) -> Result<(u32, u32)> {
        let protocols = self.atom("WM_PROTOCOLS")?;
        self.close = self.atom("WM_DELETE_WINDOW")?;
        let (name, utf8) = (self.atom("_NET_WM_NAME")?, self.atom("UTF8_STRING")?);
        let window = self.id();
        let root = self.root;
        self.send(
            Request::new(1, 0) // CreateWindow, depth copied from the parent
                .u32(window).u32(root)
                .u16(0).u16(0).u16(width).u16(height).u16(0)
                .u16(1) // InputOutput
                .u32(0) // the parent's visual
                .u32(0x2 | 0x800) // background pixel, event mask
                .u32(0xffffff)
                .u32(EXPOSURE | BUTTON_PRESS | POINTER_MOTION | LEAVE_WINDOW | KEY_PRESS | STRUCTURE_NOTIFY),
        )?;
        // ChangeProperty: WM_NAME (39) of type STRING (31), the same in Unicode, and WM_PROTOCOLS of type ATOM (4).
        let title: String = title.chars().take(256).collect();
        for (property, kind) in [(39, 31), (name, utf8)] {
            let named = Request::new(18, 0).u32(window).u32(property).u32(kind).u8(8).u8(0).u16(0);
            self.send(named.u32(title.len() as u32).data(title.as_bytes()))?;
        }
        self.send(Request::new(18, 0).u32(window).u32(protocols).u32(4).u8(32).u8(0).u16(0).u32(1).u32(self.close))?;
        let gc = self.id();
        self.send(Request::new(55, 0).u32(gc).u32(window).u32(0))?; // CreateGC
        self.send(Request::new(8, 0).u32(window))?; // MapWindow
        Ok((window, gc))
    }

    /// Copies a region of an RGB canvas into the window, in strips that fit a request.
    pub fn put_image(&mut self, (window, gc): (u32, u32), canvas: &Canvas, (x0, y0, x1, y1): (usize, usize, usize, usize)) -> Result<()> {
        if x1 <= x0 || y1 <= y0 {
            return Ok(());
        }
        let width = x1 - x0;
        let row_bytes = width * 4;
        let rows_per_strip = (self.max_request_bytes.saturating_sub(64) / row_bytes).max(1);
        let mut y = y0;
        while y < y1 {
            let rows = rows_per_strip.min(y1 - y);
            let mut data = Vec::with_capacity(rows * row_bytes);
            for row in y..y + rows {
                let start = (row * canvas.width + x0) * 3;
                for pixel in canvas.pixels[start..start + width * 3].chunks_exact(3) {
                    data.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 0]);
                }
            }
            self.send(
                Request::new(72, 2) // PutImage, ZPixmap
                    .u32(window).u32(gc)
                    .u16(width as u16).u16(rows as u16)
                    .u16(x0 as u16).u16(y as u16)
                    .u8(0).u8(24).u16(0)
                    .data(&data),
            )?;
            y += rows;
        }
        Ok(())
    }

    /// Waits for the next event, for this long at most. `None` is that nothing came.
    pub fn next_event(&mut self, wait: Option<Duration>) -> Result<Option<Event>> {
        let mut e = [0u8; 32];
        if self.early.is_empty() {
            // A time of zero would be no limit at all.
            self.wire.wait_at_most(wait.map(|it| it.max(Duration::from_millis(1))))?;
            while self.came.len() < 32 {
                match self.more() {
                    Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => return Ok(None),
                    other => other?,
                }
            }
            e.copy_from_slice(&self.exactly(32)?);
        } else {
            e = self.early.remove(0);
        }
        Ok(Some(match e[0] & 0x7f {
            0 => return Err(broken("refused a request")),
            1 => {
                self.wire.wait_at_most(None)?;
                self.exactly(u32_at(&e, 4) as usize * 4)?;
                Event::Other
            }
            2 => Event::Key { code: e[1], state: u16_at(&e, 28) },
            4 => Event::Press { button: e[1], x: i16_at(&e, 24), y: i16_at(&e, 26) },
            6 => Event::Motion { x: i16_at(&e, 24), y: i16_at(&e, 26) },
            8 => Event::Leave,
            12 => Event::Expose,
            22 => Event::Resize { width: u16_at(&e, 20), height: u16_at(&e, 22) },
            33 if u32_at(&e, 12) == self.close => Event::Close,
            _ => Event::Other,
        }))
    }
}
