// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use lru::LruCache;
use std::num::NonZeroUsize;

pub fn main() {
    let mut c: LruCache<u32, String> = LruCache::new(NonZeroUsize::new(3).unwrap());
    for i in 0..5u32 {
        println!("{:?}", c.push(i, format!("v{i}")));
    }
    println!("{}", c.len());
    println!("{:?}", c.get(&2));
    c.put(7, "seven".to_string());
    for (k, v) in c.iter() {
        println!("{k} {v}");
    }
    println!("{:?}", c.peek_lru());
    println!("{:?}", c.pop_lru());
    println!("{:?} {}", c.pop(&2), c.contains(&7));
    if let Some(v) = c.get_mut(&7) {
        v.push('!');
    }
    println!("{:?}", c.peek_mru());
}
