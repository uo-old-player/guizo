// Copyright 2026 the RPUI authors
// SPDX-License-Identifier: Apache-2.0
//
// From RPUI (https://github.com/avias8/rpui), crates/rpui/src/lib.rt, commit
// ae40c408f9b067586773701397634d4dff2b9502, under Apache-2.0.
// Modified by the Guizo project: it is a module, and the encoder of PNG files was left out.

//! A tree of elements that is made for every frame, laid out in rows and columns, turned into a scene and painted in
//! memory. Only what changed since the last frame is painted again.

pub mod color;
pub mod element;
pub mod geometry;
pub mod input;
pub mod layout;
pub mod num;
pub mod raster;
pub mod scene;
pub mod style;
pub mod text;
pub mod widgets;
pub mod window;

pub use self::color::{hsla, rgb, rgba, Rgba};
pub use self::element::{div, text, Div, Element, Text};
pub use self::geometry::{point, px_bounds, size, Bounds, Edges, Point, Size};
pub use self::style::{Align, Direction, Justify, Length, Style};
pub use self::input::{Key, KeyEvent};
pub use self::text::{FontWeight, Fonts};
pub use self::window::{Context, Render, Window};
