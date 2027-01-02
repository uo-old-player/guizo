// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Each of these leads back to itself with a larger type each time, and `main` reaches it.

use std::fmt::Debug;

struct Pair<T>(T, T);

trait Visit {
    fn visit(self, left: u32) -> u32;
}

fn in_a_tuple<T>(left: u32, value: T) {
    if left > 0 {
        in_a_tuple(left - 1, (value, 0u8));
    }
}

fn there<T: Copy>(left: u32, value: T) -> u32 {
    if left == 0 { 0 } else { back(left - 1, value) }
}

fn back<T: Copy>(left: u32, value: T) -> u32 {
    there(left, Pair(value, value).0) + there(left, [value; 2])
}

fn swapped<A, B>(left: u32, a: A, b: B) {
    if left > 0 {
        swapped(left - 1, b, Some(a));
    }
}

fn in_a_closure<F: Fn() -> u32>(left: u32, count: F) -> u32 {
    if left == 0 { count() } else { in_a_closure(left - 1, || count() + 1) }
}

fn by_reference<F: FnMut()>(left: u32, mut step: F) {
    step();
    if left > 0 {
        by_reference(left - 1, &mut step);
    }
}

impl<T> Visit for Pair<T> {
    fn visit(self, left: u32) -> u32 {
        match left {
            0 => 0,
            _ => Pair(self, unreachable_pair()).visit(left - 1),
        }
    }
}

fn unreachable_pair<T>() -> T {
    panic!("there is no other")
}

fn printed<T: Debug>(left: u32, value: T) {
    match left {
        0 => println!("{value:?}"),
        _ => printed(left - 1, vec![value]),
    }
}

/// This would end as it runs, but rustc makes the code of both sides of a branch.
fn up_to_a_size<T: Copy>(value: T) {
    if size_of::<T>() < 4 {
        up_to_a_size((value, value));
    }
}

fn main() {
    in_a_tuple(3, 1u8);
    there(3, 1u8);
    swapped(3, 1u8, 2u16);
    in_a_closure(3, || 1);
    by_reference(3, || ());
    Pair(1u8, 2).visit(0);
    printed(3, 1u8);
    up_to_a_size(1u8);
}
