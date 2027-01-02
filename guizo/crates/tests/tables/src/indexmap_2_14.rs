// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use indexmap::{IndexMap, IndexSet};

pub fn main() {
    let mut map: IndexMap<String, u64> = IndexMap::new();
    for (i, w) in "the order that they came in is the order"
        .split(' ')
        .enumerate()
    {
        *map.entry(w.to_string()).or_insert(0) += i as u64;
    }
    println!("{map:?} {:?}", map.get_index(2));
    println!(
        "{:?} {:?}",
        map.shift_remove(&"they".to_string()),
        map.swap_remove(&"the".to_string())
    );
    map.sort_keys();
    println!("{map:?} {:?} {:?}", map.first(), map.last());
    map.reverse();
    map.retain(|_, v| *v % 2 == 0);
    println!("{map:?} {}", map.len());
    let a: IndexSet<u32> = (0..60).filter(|x| x % 3 == 0).collect();
    let b: IndexSet<u32> = (0..60).rev().filter(|x| x % 5 == 0).collect();
    println!("{:?}", a.intersection(&b).collect::<Vec<_>>());
    println!("{:?}", b.difference(&a).collect::<Vec<_>>());
    let mut c = b.clone();
    c.sort();
    println!("{:?} {c:?}", c.pop());
}
