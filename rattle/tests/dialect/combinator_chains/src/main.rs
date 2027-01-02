// Copyright 2026 Open Rattle contributors
// SPDX-License-Identifier: Apache-2.0

//! Methods that wrap a generic function or an `impl Trait`, where only the last call says what they parse.

use std::marker::PhantomData;

trait Error<I> {
    fn new(input: &I) -> Self;
}

impl<I> Error<I> for () {
    fn new(_: &I) {}
}

struct Void<F, I, O, E>(F, PhantomData<(I, O, E)>);

trait Parser<I, O, E> {
    fn parse(&mut self, input: &mut I) -> Result<O, E>;

    fn void(self) -> Void<Self, I, O, E>
    where
        Self: Sized,
    {
        Void(self, PhantomData)
    }
}

impl<I, O, E, F: Parser<I, O, E>> Parser<I, (), E> for Void<F, I, O, E> {
    fn parse(&mut self, input: &mut I) -> Result<(), E> {
        self.0.parse(input).map(|_| ())
    }
}

impl<I, O, E, F: FnMut(&mut I) -> Result<O, E>> Parser<I, O, E> for F {
    fn parse(&mut self, input: &mut I) -> Result<O, E> {
        self(input)
    }
}

fn optional<I, O, E: Error<I>, P: Parser<I, O, E>>(mut parser: P) -> impl Parser<I, Option<O>, E> {
    move |input: &mut I| Ok(parser.parse(input).ok())
}

fn end<I: PartialEq<u32>, E: Error<I>>(input: &mut I) -> Result<u8, E> {
    if *input == 0 { Ok(1) } else { Err(E::new(input)) }
}

fn may_end(input: &mut u32) -> Result<(), ()> {
    optional(end).void().parse(input)
}

fn has_to_end(input: &mut u32) -> Result<(), ()> {
    end.void().parse(input)
}

fn main() {
    println!("{:?} {:?}", may_end(&mut 0), may_end(&mut 1));
    println!("{:?} {:?}", has_to_end(&mut 0), has_to_end(&mut 1));
}
