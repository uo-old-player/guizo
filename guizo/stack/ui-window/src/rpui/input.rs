// Copyright 2026 the RPUI authors
// SPDX-License-Identifier: Apache-2.0
//
// From RPUI (https://github.com/avias8/rpui), crates/rpui/src/input.rt, commit
// ae40c408f9b067586773701397634d4dff2b9502, under Apache-2.0.
// Modified by the Guizo project: the file is `.rs`, and it is a module of `rpui`.

//! Keyboard input.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Char(char),
    Backspace,
    Delete,
    Enter,
    Tab,
    Escape,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyEvent {
    pub key: Key,
    pub shift: bool,
    pub ctrl: bool,
}

impl KeyEvent {
    pub fn plain(key: Key) -> KeyEvent {
        KeyEvent { key, shift: false, ctrl: false }
    }
}

/// The key events that typing `text` would make.
pub fn typing(text: &str) -> Vec<KeyEvent> {
    text.chars().map(|c| KeyEvent::plain(Key::Char(c))).collect()
}
