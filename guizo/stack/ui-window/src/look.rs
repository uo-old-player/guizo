// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// It works with RPUI (https://github.com/avias8/rpui) at commit
// ae40c408f9b067586773701397634d4dff2b9502, which is in `rpui`. Nothing in this file is from there.

//! How an element looks: what its tag gives it, then its utility classes (`ui::utility`), then its `style`.
//!
//! This is a part of CSS, not CSS. What it does not know it leaves out, as a browser does. There are no style sheets,
//! and a margin is space around the element that does not collapse into its neighbour's.

use crate::rpui::geometry::Edges;
use crate::rpui::{Align, Direction, FontWeight, Justify, Length, Rgba, Style, rgb, rgba};
use ui::element::Node;

pub const INK: u32 = 0x1f2328;
pub const QUIET: u32 = 0x6b7280;
const LINE: u32 = 0xc9ced6;

/// The style of an element, and what the layout takes from elsewhere.
pub struct Look {
    pub style: Style,
    pub margin: Edges,
    pub hidden: bool,
}

/// Tags whose text and siblings stand on one line.
pub fn is_inline(tag: &str) -> bool {
    matches!(
        tag,
        "a" | "abbr" | "b" | "button" | "cite" | "code" | "em" | "i" | "img" | "input" | "kbd" | "label" | "mark"
            | "output" | "q" | "s" | "select" | "small" | "span" | "strong" | "sub" | "sup" | "time" | "u" | "var"
    )
}

/// Tags that a page has and nobody sees.
fn is_silent(tag: &str) -> bool {
    matches!(tag, "head" | "link" | "meta" | "script" | "style" | "template" | "title" | "option" | "datalist")
}

pub fn attr<'a>(node: &'a Node, name: &str) -> Option<&'a str> {
    node.attrs().iter().find(|(it, _)| it == name).map(|(_, value)| value.as_str())
}

/// What the user has to click or type into.
pub fn is_box(node: &Node) -> bool {
    matches!(attr(node, "type"), Some("checkbox" | "radio"))
}

pub fn look(node: &Node) -> Look {
    let mut look = Look { style: Style::new(), margin: Edges::zero(), hidden: is_silent(node.tag()) };
    let style = &mut look.style;
    let mut heading = |size: f32| {
        style.text_size = Some(size);
        style.font_weight = Some(FontWeight::Bold);
    };
    match node.tag() {
        "h1" => heading(28.0),
        "h2" => heading(24.0),
        "h3" => heading(18.0),
        "h4" | "h5" | "h6" | "b" | "strong" => heading(14.0),
        "small" => style.text_size = Some(12.0),
        "a" => style.text_color = Some(rgb(0x0b5cad)),
        "code" | "kbd" | "pre" => {
            style.background = Some(rgb(0xf0f1f3));
            style.corner_radius = 4.0;
            style.padding = Edges { top: 1.0, bottom: 1.0, left: 4.0, right: 4.0 };
        }
        "mark" => style.background = Some(rgb(0xfff3a3)),
        "button" => {
            boxed(style);
            style.background = Some(rgb(0xf6f7f9));
            style.justify = Justify::Center;
            style.flex_shrink = 0.0;
        }
        "input" if is_box(node) => {
            boxed(style);
            style.padding = Edges::zero();
            (style.width, style.height) = (Length::Px(18.0), Length::Px(18.0));
            style.justify = Justify::Center;
            style.corner_radius = if attr(node, "type") == Some("radio") { 9.0 } else { 4.0 };
            style.flex_shrink = 0.0;
        }
        "input" | "select" | "textarea" => {
            boxed(style);
            style.overflow_hidden = true;
            style.width = Length::Px(220.0);
        }
        "hr" => {
            style.height = Length::Px(1.0);
            style.background = Some(rgb(LINE));
        }
        "ul" | "ol" => look.margin.left = 8.0,
        "tr" => style.direction = Direction::Row,
        "td" | "th" => style.padding = Edges { top: 4.0, bottom: 4.0, left: 8.0, right: 8.0 },
        "blockquote" => look.margin.left = 24.0,
        _ => {}
    }
    if node.tag() == "th" {
        look.style.font_weight = Some(FontWeight::Bold);
    }
    if matches!(node.tag(), "td" | "th") {
        look.style.flex_grow = 1.0;
    }
    if !is_inline(node.tag()) && node.tag() != "tr" {
        look.style.gap = 8.0;
    }
    let plain = look.style.background;
    for class in attr(node, "class").unwrap_or("").split_whitespace() {
        // `.p-4 { padding: 1rem; }`, or `.hover\:p-4:hover { .. }`. A rule for a screen's width starts with `@`.
        let Some(rule) = ui::utility::rule(class).filter(|rule| !rule.starts_with('@')) else {
            continue;
        };
        let Some((selector, declarations)) = rule.trim_end_matches('}').split_once('{') else {
            continue;
        };
        if selector.trim_end().ends_with(":hover") {
            let mut hovered = Look { style: Style::new(), margin: Edges::zero(), hidden: false };
            apply(declarations, &mut hovered);
            look.style.hover_background = hovered.style.background.or(look.style.hover_background);
        } else if !selector.trim_end().ends_with(":focus") {
            apply(declarations, &mut look);
        }
    }
    apply(attr(node, "style").unwrap_or(""), &mut look);
    // A button that the app gave a colour keeps it under the mouse, or its text could not be read any more.
    if node.tag() == "button" && look.style.hover_background.is_none() && look.style.background == plain {
        look.style.hover_background = Some(rgb(0xe6e9ee));
    }
    if attr(node, "disabled").is_some() {
        look.style.text_color = Some(rgb(QUIET));
        look.style.hover_background = None;
    }
    look.hidden |= attr(node, "hidden").is_some() || attr(node, "type") == Some("hidden");
    look
}

fn boxed(style: &mut Style) {
    style.direction = Direction::Row;
    style.align = Align::Center;
    style.padding = Edges { top: 6.0, bottom: 6.0, left: 12.0, right: 12.0 };
    style.background = Some(rgb(0xffffff));
    (style.border_width, style.border_color) = (1.0, rgb(LINE));
    style.corner_radius = 6.0;
}

fn apply(declarations: &str, look: &mut Look) {
    for declaration in declarations.split(';') {
        if let Some((name, value)) = declaration.split_once(':') {
            let value = value.trim();
            declare(name.trim(), value.strip_suffix("!important").unwrap_or(value).trim(), look);
        }
    }
}

fn declare(name: &str, value: &str, look: &mut Look) {
    let style = &mut look.style;
    if let Some((edges, side)) = name.strip_prefix("padding").map(|side| (&mut style.padding, side)) {
        return sides(edges, side, value);
    }
    if let Some(side) = name.strip_prefix("margin") {
        return sides(&mut look.margin, side, value);
    }
    match name {
        "display" => {
            look.hidden = value == "none";
            if value == "flex" {
                style.direction = Direction::Row;
                style.gap = 0.0;
            }
        }
        "flex-direction" => {
            style.direction = if value.starts_with("column") { Direction::Column } else { Direction::Row };
        }
        "gap" => style.gap = pixels(value).unwrap_or(style.gap),
        "width" => style.width = length(value).unwrap_or(style.width),
        "height" => style.height = length(value).unwrap_or(style.height),
        "min-width" => style.min_width = pixels(value).unwrap_or(style.min_width),
        "flex" | "flex-grow" => {
            style.flex_grow = value.split_whitespace().next().and_then(|it| it.parse().ok()).unwrap_or(style.flex_grow).max(0.0);
        }
        "align-items" => {
            style.align = match value {
                "center" => Align::Center,
                "flex-start" | "start" => Align::Start,
                "flex-end" | "end" => Align::End,
                "stretch" => Align::Stretch,
                _ => style.align,
            }
        }
        "justify-content" => {
            style.justify = match value {
                "center" => Justify::Center,
                "flex-start" | "start" => Justify::Start,
                "flex-end" | "end" => Justify::End,
                "space-between" => Justify::SpaceBetween,
                _ => style.justify,
            }
        }
        "overflow" | "overflow-y" => match value {
            "hidden" | "clip" => style.overflow_hidden = true,
            "auto" | "scroll" => style.overflow_scroll_y = true,
            _ => {}
        },
        "color" => style.text_color = color(value).or(style.text_color),
        "background" | "background-color" => style.background = color(value).or(style.background),
        "border-radius" => style.corner_radius = pixels(value).unwrap_or(style.corner_radius),
        "border-color" => style.border_color = color(value).unwrap_or(style.border_color),
        "border" => {
            style.border_width = 0.0;
            for part in value.split_whitespace() {
                style.border_width = pixels(part).unwrap_or(style.border_width);
                style.border_color = color(part).unwrap_or(style.border_color);
            }
        }
        "font-size" => style.text_size = pixels(value).or(style.text_size),
        "font-weight" => {
            style.font_weight = match value {
                "bold" | "bolder" | "600" | "700" | "800" | "900" => Some(FontWeight::Bold),
                _ => Some(FontWeight::Regular),
            }
        }
        _ => {}
    }
}

fn sides(edges: &mut Edges, side: &str, value: &str) {
    let one = pixels(value);
    match (side, one) {
        ("", _) => {
            let all: Vec<f32> = value.split_whitespace().map_while(pixels).collect();
            let at = |i: usize| all.get(i).copied();
            if let Some(top) = at(0) {
                let right = at(1).unwrap_or(top);
                *edges = Edges { top, right, bottom: at(2).unwrap_or(top), left: at(3).unwrap_or(right) };
            }
        }
        ("-top", Some(it)) => edges.top = it,
        ("-right", Some(it)) => edges.right = it,
        ("-bottom", Some(it)) => edges.bottom = it,
        ("-left", Some(it)) => edges.left = it,
        _ => {}
    }
}

fn length(value: &str) -> Option<Length> {
    match value.strip_suffix('%') {
        Some(part) => Some(Length::Relative(part.parse::<f32>().ok().filter(|it| (0.0..=100.0).contains(it))? / 100.0)),
        None if value == "auto" => Some(Length::Auto),
        None => pixels(value).map(Length::Px),
    }
}

/// `12px`, `1.5rem`, `1.5em` or `0`. Nothing is negative, and nothing larger than a wall.
fn pixels(value: &str) -> Option<f32> {
    let (number, unit) = if let Some(it) = value.strip_suffix("rem") {
        (it, 16.0)
    } else if let Some(it) = value.strip_suffix("em") {
        (it, 16.0)
    } else {
        (value.strip_suffix("px").unwrap_or(value), 1.0)
    };
    let number: f32 = number.parse().ok()?;
    (0.0..=16384.0).contains(&(number * unit)).then_some(number * unit)
}

pub fn color(value: &str) -> Option<Rgba> {
    if let Some(digits) = value.strip_prefix('#') {
        let number = u32::from_str_radix(digits, 16).ok()?;
        return match digits.len() {
            3 => {
                let twice = |shift: u32| (number >> shift & 15) * 17;
                Some(rgb(twice(8) << 16 | twice(4) << 8 | twice(0)))
            }
            6 => Some(rgb(number)),
            8 => Some(rgba(number)),
            _ => None,
        };
    }
    if let Some(inside) = value.strip_prefix("rgb(").and_then(|it| it.strip_suffix(')')) {
        let mut all = inside.split([',', ' ']).filter(|it| !it.is_empty()).map(|it| it.parse::<u8>().ok());
        let mut next = || all.next().flatten().map(u32::from);
        return Some(rgb(next()? << 16 | next()? << 8 | next()?));
    }
    Some(match value {
        "transparent" | "none" => Rgba::transparent(),
        "black" => rgb(0x000000),
        "white" => rgb(0xffffff),
        "red" => rgb(0xff0000),
        "green" => rgb(0x008000),
        "blue" => rgb(0x0000ff),
        "yellow" => rgb(0xffff00),
        "orange" => rgb(0xffa500),
        "gray" | "grey" => rgb(0x808080),
        _ => return None,
    })
}
