// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Generic functions that call themselves and yet need a finite number of types, as rustc has it.

use std::fmt::Debug;

/// It has the same two types in either order.
fn swapped<A: Debug, B: Debug>(left: u32, a: A, b: B) {
    println!("{a:?} {b:?}");
    if left > 0 {
        swapped(left - 1, b, a);
    }
}

/// The larger type goes to a parameter that never comes back.
fn wrapped_once<T: Copy + Debug>(left: u32, value: T) {
    show((value, [value; 2]));
    if left > 0 {
        wrapped_once(left - 1, value);
    }
}

fn show<T: Debug>(value: T) {
    println!("{value:?}");
}

/// Each call has a smaller type, and `u8` ends it.
trait Peel {
    fn depth() -> u32;

    fn peel(self) -> u32;
}

impl Peel for u8 {
    fn depth() -> u32 {
        0
    }

    fn peel(self) -> u32 {
        u32::from(self)
    }
}

impl<T: Peel> Peel for Option<T> {
    fn depth() -> u32 {
        T::depth() + 1
    }

    fn peel(self) -> u32 {
        match self {
            Some(inner) => peeled(inner) + 1,
            None => T::depth(),
        }
    }
}

fn peeled<T: Peel>(value: T) -> u32 {
    value.peel()
}

/// Its item is smaller than it, so this wraps a type that shrinks.
trait Nested {
    type Inner: Nested;

    fn inner(self) -> Option<Self::Inner>;
}

impl Nested for u8 {
    type Inner = u8;

    fn inner(self) -> Option<u8> {
        None
    }
}

impl<T: Nested> Nested for Vec<T> {
    type Inner = T;

    fn inner(mut self) -> Option<T> {
        self.pop()
    }
}

fn unwrapped<T: Nested>(steps: u32, value: T) -> u32 {
    match value.inner() {
        Some(inner) => unwrapped::<Vec<T::Inner>>(steps + 1, vec![inner]).min(steps + 1),
        None => steps,
    }
}

/// `T::Inner` may be as large as `T`, so this grows for some types and not for these.
fn by_part<T: Nested>(value: T) -> u32 {
    match value.inner() {
        Some(inner) => by_part(inner) + 1,
        None => 0,
    }
}

/// The last call never runs, whatever `T` is.
#[allow(unreachable_code)]
fn stops_first<T: Debug>(value: T) -> usize {
    return size_of::<T>();
    stops_first(Some(value))
}

#[allow(unreachable_code)]
fn panics_first<T: Debug>(value: T) {
    panic!("{value:?}");
    panics_first(Some(value))
}

/// Nothing that isn't generic calls it.
#[allow(dead_code)]
fn never_called<T>(value: T) {
    never_called(Some(value));
}

/// Nothing calls it.
#[allow(dead_code)]
fn also_never_called() {
    never_called(1u8);
}

/// The closure's type names `F`, but the call gives `F` itself.
fn repeat<F: FnMut(u32)>(left: u32, step: &mut F) {
    let mut both = |it| step(it);
    both(left);
    if left > 0 {
        repeat(left - 1, step);
    }
}

/// A `dyn` hides the type of the last closure.
fn hidden(left: u32, count: &dyn Fn() -> u32) -> u32 {
    if left == 0 { count() } else { hidden(left - 1, &|| count() + 1) }
}

fn sorted<T: Ord + Copy>(items: &[T]) -> Vec<T> {
    let Some((&first, rest)) = items.split_first() else {
        return Vec::new();
    };
    let part = |keeps: &dyn Fn(&T) -> bool| {
        let kept: Vec<T> = rest.iter().filter(|it| keeps(it)).copied().collect();
        sorted(&kept)
    };
    let mut all = part(&|it| *it < first);
    all.push(first);
    all.extend(part(&|it| *it >= first));
    all
}

fn main() {
    swapped(2, 1u8, "two");
    wrapped_once(1, 7u16);
    println!("{} {}", peeled(Some(Some(5u8))), <Option<Option<u8>> as Peel>::depth());
    println!("{}", by_part(vec![vec![vec![1u8]]]));
    println!("{}", unwrapped(0, Vec::<u8>::new()));
    println!("{}", stops_first(1u8));
    if std::env::args().count() == 0 {
        panics_first(1u8);
    }
    let mut sum = 0;
    repeat(4, &mut |it| sum += it);
    println!("{sum} {}", hidden(5, &|| 2));
    println!("{:?}", sorted(&[3, 1, 2, 3]));
}
