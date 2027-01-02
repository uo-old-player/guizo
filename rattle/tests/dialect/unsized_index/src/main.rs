// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! `Index` and `IndexMut` of a type of one's own, for slices and for text.

use std::ops::{self, Index, IndexMut};

#[derive(Clone, Copy)]
struct Span {
    start: usize,
    end: usize,
}

#[derive(Clone, Copy)]
struct Id(u32);

struct Tail<T>(T);

impl Index<Span> for [u8] {
    type Output = [u8];

    fn index(&self, span: Span) -> &Self::Output {
        &self[span.start..span.end]
    }
}

impl IndexMut<Span> for [u8] {
    fn index_mut(&mut self, Span { start, end }: Span) -> &mut [u8] {
        &mut self[start..end]
    }
}

impl ops::Index<Span> for str {
    type Output = str;

    fn index(&self, span: Span) -> &str {
        &self[span.start..span.end]
    }
}

impl<T> Index<Id> for [T] {
    type Output = T;

    #[inline]
    fn index(&self, id: Id) -> &T {
        &self[id.0 as usize]
    }
}

impl<T> IndexMut<Id> for [T] {
    #[inline]
    fn index_mut(&mut self, id: Id) -> &mut T {
        &mut self[id.0 as usize]
    }
}

impl<T> Index<Tail<usize>> for [T] {
    type Output = [T];

    fn index(&self, tail: Tail<usize>) -> &[T] {
        &self[tail.0..]
    }
}

fn main() {
    let span = Span { start: 6, end: 11 };
    let text = "hello world";
    println!("{} {}", &text[span], text[span].len());

    let mut list = [1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];
    let bytes: &mut [u8] = &mut list;
    bytes[span][0] = 70;
    bytes[Id(1)] += 20;
    println!("{:?} {}", &bytes[span], bytes[Id(1)]);
    let shared: &[u8] = bytes;
    println!("{:?}", &shared[Tail(9)][..2]);

    let mut names = vec![String::from("a"), String::from("b")];
    names[..][Id(1)].push('c');
    println!("{} {}", names[..][Id(0)], names[..][Id(1)]);
}
