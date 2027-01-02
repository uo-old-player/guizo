// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

use bitflags::{Flags, bitflags};

bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Access: u32 {
        const READ = 0b001;
        const WRITE = 0b010;
        const RUN = 0b100;
        const ALL_OF_IT = Self::READ.bits() | Self::WRITE.bits() | Self::RUN.bits();
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Open(u8);

bitflags! {
    impl Open: u8 {
        const LOW = 1;
        const HIGH = 0x80;
        const _ = !0;
    }
}

fn count<F: Flags<Bits = u32>>(value: F) -> usize {
    value.iter().count()
}

fn main() {
    let mut a = Access::READ | Access::WRITE;
    println!("{a:?} {:?} {:?}", Access::empty(), Access::all());
    println!("{} {:x} {:X} {:o} {:010b}", a.bits(), a, a, a, a);
    println!("{:?} {:?}", Access::from_bits(3), Access::from_bits(8));
    println!("{:?} {:?}", Access::from_bits_truncate(9), Access::from_bits_retain(9));
    println!("{:?} {:?}", Access::from_name("RUN"), Access::from_name("run"));
    a.insert(Access::RUN);
    a.remove(Access::READ);
    a.toggle(Access::WRITE);
    a.set(Access::READ, true);
    println!("{a:?} {} {}", a.contains(Access::RUN), a.intersects(Access::WRITE));
    println!("{:?} {:?} {:?}", !a, a - Access::RUN, a ^ Access::all());
    println!("{:?} {:?}", a & Access::READ, a.complement().union(Access::READ));
    for (name, flag) in Access::all().iter_names() {
        println!("{name} {}", flag.bits());
    }
    let joined: Access = [Access::READ, Access::RUN].into_iter().collect();
    println!("{joined:?} {} {}", count(joined), joined < Access::ALL_OF_IT);
    let mut text = String::new();
    bitflags::parser::to_writer(&Access::from_bits_retain(0x13), &mut text).unwrap();
    println!("{text}");
    for input in ["READ | RUN", "", "0x10 | WRITE", "READ | nope", "0xzz", "|"] {
        match bitflags::parser::from_str::<Access>(input) {
            Ok(value) => println!("{input:?} -> {value:?}"),
            Err(error) => println!("{input:?}: {error}"),
        }
    }
    let mut open = Open::LOW | Open::HIGH;
    open.insert(Open::from_bits_retain(4));
    println!("{open:?} {} {:?}", open.bits(), Open::from_bits(0x42));
}
