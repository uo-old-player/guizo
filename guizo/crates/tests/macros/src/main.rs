// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
use async_trait::async_trait;
use bytemuck::{Pod, Zeroable};
use std::future::Future;
use std::pin::pin;
use std::str::FromStr;
use std::task::{Context, Poll, Waker};
use strum::{AsRefStr, Display, EnumCount, EnumIter, EnumString, IntoEnumIterator};

#[derive(Debug, Clone, Copy, PartialEq, Display, EnumString, EnumIter, EnumCount, AsRefStr)]
#[strum(serialize_all = "kebab-case")]
enum Direction { NorthEast, #[strum(serialize = "s", to_string = "south")] South, West }

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
struct Header { id: u16, len: u16, serial: u32 }

#[async_trait]
trait Store: Sync {
    async fn load(&self, key: &str) -> Option<u32>;
    async fn twice(&self, key: &str) -> u32 { self.load(key).await.unwrap_or(0) * 2 }
}
struct Fixed(u32);
#[async_trait]
impl Store for Fixed {
    async fn load(&self, key: &str) -> Option<u32> {
        if key == "a" { Some(self.0) } else { None }
    }
}

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(v) = f.as_mut().poll(&mut cx) { return v; } }
}

#[rustversion::since(1.80)]
fn since() -> &'static str { "a compiler of today" }
#[rustversion::before(1.80)]
fn since() -> &'static str { "an old compiler" }

mod sizes {
    pastey::paste! {
        pub fn [<get_ width>]() -> u32 { 40 }
        pub fn [<get_ height>]() -> u32 { 2 }
    }
    pastey::paste!(pub fn [<get_ depth>]() -> u32 { 5 });
}

#[cfg(target_pointer_width = "64")]
include!("large.rs");

fn main() {
    for d in Direction::iter() { println!("{} {:?} {}", d, d, d.as_ref()); }
    println!("{} {:?} {:?}", Direction::COUNT, Direction::from_str("s"), Direction::from_str("up"));
    let h = Header { id: 0x1b, len: 37, serial: 7 };
    let b = bytemuck::bytes_of(&h);
    println!("{:?} {:?}", b, bytemuck::pod_read_unaligned::<Header>(b) == h);
    let s: Box<dyn Store> = Box::new(Fixed(21));
    println!("{:?} {}", block_on(s.load("a")), block_on(s.twice("a")) + block_on(s.twice("b")));
    println!("{} {} {}", since(), sizes::get_width() + sizes::get_height() * sizes::get_depth(), r#sum(r#LARGE, 1));
}
