// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! What Rust takes with `?Sized`: functions and types that get a `dyn` through a reference, and slices with a name.

use std::collections::BTreeSet;
use std::mem;

trait Shape {
    fn area(&self) -> u64;
    fn grow(&mut self, by: u64);
}

#[derive(Debug, Clone)]
struct Square(u64);
struct Pair {
    sides: (u64, u64),
}

impl Shape for Square {
    fn area(&self) -> u64 {
        self.0 * self.0
    }
    fn grow(&mut self, by: u64) {
        self.0 += by;
    }
}

impl Shape for Pair {
    fn area(&self) -> u64 {
        self.sides.0 * self.sides.1
    }
    fn grow(&mut self, by: u64) {
        self.sides = (self.sides.0 + by, self.sides.1 + by);
    }
}

fn twice<S: Shape + ?Sized>(shape: &S) -> u64 {
    // A bracket in a text, "{", or in a character says nothing of the function.
    let open = '{';
    2 * shape.area() + u64::from(open == '}')
}

fn grown<'a, S>(shape: &'a mut S, by: u64) -> &'a mut u64
where
    S: Shape + ?Sized,
{
    shape.grow(by);
    Box::leak(Box::new(twice(shape)))
}

fn sum(first: &(impl Shape + ?Sized), second: &dyn Shape) -> u64 {
    first.area() + twice(second)
}

#[derive(Debug)]
struct Scaled<'a, S: ?Sized> {
    shape: &'a S,
    by: u64,
}

impl<'a, S: Shape + ?Sized> Scaled<'a, S> {
    fn new(shape: &'a S, by: u64) -> Self {
        Scaled { shape, by }
    }
}

impl<S: Shape + ?Sized> Shape for Scaled<'_, S> {
    fn area(&self) -> u64 {
        self.shape.area() * self.by
    }
    fn grow(&mut self, by: u64) {
        self.by += by;
    }
}

type Names = [String];

fn known<S: AsRef<str>>(names: &Names, asked: &[S]) -> Vec<String> {
    let names: BTreeSet<&str> = names.iter().map(|name| name.as_str()).collect();
    asked.iter().map(AsRef::as_ref).filter(|one| names.contains(one)).map(str::to_owned).collect()
}

struct Table {
    rows: Box<[u32]>,
}

impl Table {
    fn bytes(&self) -> usize {
        mem::size_of::<Self>() + mem::size_of_val(&*self.rows)
    }
}

/// A trait that text has by the impl for all types.
trait Shown {
    fn shown(&self) -> String;
}

impl<T: ?Sized + ToString> Shown for T {
    fn shown(&self) -> String {
        format!("<{}>", self.to_string())
    }
}

fn both_shown<T: ?Sized + Shown, U: Shown + ?Sized>(one: &T, other: &U) -> String {
    one.shown() + &other.shown()
}

struct Ruler;

impl Ruler {
    fn long<T: Shown + ?Sized>(&self, value: &T) -> usize {
        value.shown().len()
    }
}

/// More steps than the compiler takes for a constant when nobody asks for more.
const fn steps() -> [u32; 4096] {
    let mut made = [0u32; 4096];
    let mut at = 0;
    while at < 4096 * 256 {
        made[at % 4096] = made[at % 4096].wrapping_mul(31).wrapping_add(at as u32);
        at += 1;
    }
    made
}

#[allow(long_running_const_eval)]
static STEPS: [u32; 4096] = steps();

fn main() {
    let mut shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(3)), Box::new(Pair { sides: (2, 5) })];
    for shape in &shapes {
        println!("{} {}", twice(shape.as_ref()), sum(shape.as_ref(), &Square(1)));
        println!("{}", Scaled::new(shape.as_ref(), 10).area());
    }
    for shape in &mut shapes {
        println!("{}", grown(shape.as_mut(), 1));
    }
    let square = Square(4);
    let mut scaled = Scaled::new(&square, 3);
    scaled.grow(1);
    println!("{} {} {:?}", twice(&scaled), sum(&square, &scaled), square);
    println!("{:?}", known(&["a".to_string(), "b".to_string()], &["b", "c"]));
    println!("{}", Table { rows: vec![1, 2, 3].into() }.bytes());
    println!("{} {}", STEPS[1], STEPS[4095]);
    println!("{} {}", both_shown("text", &7u8), both_shown(&'c', String::from("abc").as_str()));
    println!("{} {}", Ruler.long("a"), Ruler.long(&12));
}
