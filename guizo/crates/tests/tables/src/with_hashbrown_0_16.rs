// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use hashbrown_0_16::{HashMap, HashSet, HashTable, hash_map::Entry};
use std::hash::{BuildHasher, RandomState};

pub fn main() {
    let mut m: HashMap<String, u64> = HashMap::new();
    for (i, w) in "the order that they came in is the order"
        .split(' ')
        .enumerate()
    {
        match m.entry(w.to_string()) {
            Entry::Occupied(mut o) => *o.get_mut() += 100,
            Entry::Vacant(v) => {
                v.insert(i as u64);
            }
        }
    }
    let mut pairs: Vec<_> = m.iter().collect();
    pairs.sort();
    println!(
        "{pairs:?} {} {:?} {:?}",
        m.len(),
        m.get(&"order".to_string()),
        m.contains_key(&"none".to_string())
    );
    drop(pairs);
    println!("{:?}", m.remove(&"they".to_string()));
    m.retain(|_, v| *v % 2 == 0);
    let mut drained: Vec<_> = m.drain().collect();
    drained.sort();
    println!("{drained:?} {}", m.is_empty());

    let a: HashSet<u32> = (0..2000).filter(|x| x % 3 == 0).collect();
    let b: HashSet<u32> = (0..2000).filter(|x| x % 5 == 0).collect();
    println!(
        "{} {} {}",
        a.intersection(&b).count(),
        a.union(&b).map(|&x| x as u64).sum::<u64>(),
        a.difference(&b).count()
    );

    let s = RandomState::new();
    let mut t: HashTable<u64> = HashTable::new();
    for i in 0..5000u64 {
        t.insert_unique(s.hash_one(i), i, |&v| s.hash_one(v));
    }
    for i in (0..5000u64).step_by(7) {
        if let Ok(e) = t.find_entry(s.hash_one(i), |&v| v == i) {
            e.remove();
        }
    }
    println!("{} {}", t.len(), t.iter().sum::<u64>());
    let mut zs: HashSet<()> = HashSet::new();
    println!("{} {} {}", zs.insert(()), zs.insert(()), zs.len());
}
