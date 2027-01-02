// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
use fixedbitset::FixedBitSet;
use flate2::{read::GzDecoder, write::GzEncoder, Compression};
use indexmap::IndexMap;
use smallvec::{smallvec, SmallVec};
use std::io::{Read, Write};

fn main() {
    let mut few: SmallVec<[u32; 4]> = smallvec![1, 2, 3];
    println!("{few:?} {}", few.spilled());
    few.extend([4, 5, 6]);
    println!("{few:?} {}", few.spilled());

    let mut map = IndexMap::new();
    for (i, w) in "the order that they came in is the order".split(' ').enumerate() { map.entry(w).or_insert(i); }
    map.shift_remove(&"they");
    println!("{map:?} {:?}", map.get_index(2));

    let mut by_name: IndexMap<String, u32> = [("b".to_string(), 1), ("a".to_string(), 2)].into_iter().collect();
    let name = String::from("b");
    println!("{} {:?} {:?}", by_name.contains_key("a"), by_name.get(name.as_str()), by_name.get(&name));
    println!("{:?} {:?} {by_name:?}", by_name.shift_remove("b"), by_name.get("b"));
    let by_path: IndexMap<Vec<u8>, char> = [(vec![1, 2], 'x')].into_iter().collect();
    println!("{:?} {:?}", by_path.get(&[1, 2][..]), by_path.get(&vec![2]));

    let text = "a line that repeats itself\n".repeat(400);
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(text.as_bytes()).unwrap();
    let packed = gz.finish().unwrap();
    let mut back = String::new();
    GzDecoder::new(&packed[..]).read_to_string(&mut back).unwrap();
    println!("{} {} {}", text.len(), packed.len(), back == text);
    println!("{:?}", GzDecoder::new(&packed[..20]).read_to_string(&mut back).map_err(|e| e.kind()));

    let mut slots = slab::Slab::new();
    let first = slots.insert("a");
    let second = slots.insert("b");
    slots.remove(first);
    let mut copy = slab::Slab::new();
    copy.clone_from(&slots);
    println!("{second} {} {:?}", copy.len(), copy.get(second));

    let mut bits = FixedBitSet::with_capacity(8);
    bits.insert(3);
    let mut bit_copy = FixedBitSet::with_capacity(130);
    bit_copy.insert(129);
    bit_copy.clone_from(&bits);
    println!("{} {:?}", bit_copy.len(), bit_copy.ones().collect::<Vec<_>>());
}
