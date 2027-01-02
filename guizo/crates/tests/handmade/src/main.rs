// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//! A project with two crates of macros of its own, `marks` and `plain`, that nobody published.
use marks::{Describe, counted, table};
use plain::{Named, backwards};
use std::sync::atomic::Ordering;

trait Describe {
    fn describe(&self) -> String;
}

#[derive(Debug, Describe, Named)]
#[describe(name = "book")]
struct Book {
    title: String,
    #[describe(name = "year")]
    printed: u16,
    #[describe(skip)]
    #[allow(dead_code)]
    shelf: Option<u8>,
}

#[derive(Describe)]
struct Pair<T: std::fmt::Debug, const N: usize>(T, [u8; N]);

#[derive(Describe)]
enum Shape {
    #[describe(name = "dot")]
    Point,
    Circle(f64),
    Box { wide: f64, high: f64 },
}

#[counted]
fn double(number: u32) -> u32 {
    number * 2
}

/// Counts by ten.
#[counted(step = 10)]
fn joined(left: &str, right: &str) -> String {
    if left.is_empty() {
        return right.to_string();
    }
    format!("{left}-{right}")
}

#[plain::renamed(short)]
fn a_name_that_is_too_long(of: &str) -> usize {
    of.len()
}

table! { PORTS: "smtp" => 25, "http" => 80, "dns" => 53 }

mod inside {
    use marks::*;

    table! { SIZES: "small" => 1, "large" => 100 }

    #[counted]
    pub fn sum() -> u32 {
        SIZES.iter().map(|row| row.1).sum()
    }
}

struct Machine {
    speed: u32,
}

impl Machine {
    #[plain::renamed(faster)]
    fn quicker(&mut self, by: u32) -> u32 {
        self.speed += by;
        self.speed
    }
}

fn main() {
    let book = Book { title: "A \"quoted\" one".to_string(), printed: 1984, shelf: None };
    println!("{}: {}", Book::NAME, book.describe());
    println!("{}", Pair("left", [1, 2, 3]).describe());
    for shape in [Shape::Point, Shape::Circle(1.5), Shape::Box { wide: 1.0, high: 2.0 }] {
        let area = match &shape {
            Shape::Point => 0.0,
            Shape::Circle(radius) => radius * radius * 3.0,
            Shape::Box { wide, high } => wide * high,
        };
        println!("{} {area}", shape.describe());
    }

    println!("{} {}", double(4), double(double(5)));
    println!("{} {}", joined("", "a"), joined("a", "b"));
    println!("{} {}", DOUBLE_CALLS.load(Ordering::Relaxed), JOINED_CALLS.load(Ordering::Relaxed));
    println!("{}", short("four"));
    println!("{}", Machine { speed: 3 }.faster(4));

    println!("{PORTS:?}");
    println!("{} {}", inside::sum(), inside::SUM_CALLS.load(Ordering::Relaxed));

    // In the place of a value, of statements, and inside another macro.
    let nine = backwards!(3 - 12);
    println!("{nine} {}", backwards!(2 * 21));
    backwards! { ; 7 = seven let }
    println!("{:?}", vec![seven, plain::count_tokens!(a (b, c) { d }), backwards!(1 - 10)]);
    assert_eq!(plain::count_tokens!(), 0);
}
