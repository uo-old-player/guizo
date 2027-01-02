// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Values that `asm!` computes. rustc builds the same file, and it has to print the same.

use core::arch::asm;

fn add(a: u64, b: u64) -> u64 {
    let mut sum = a;
    unsafe { asm!("add {0}, {1}", inout(reg) sum, in(reg) b, options(pure, nomem, nostack)) };
    sum
}

fn add_split(a: u32, b: u32) -> u32 {
    let sum: u32;
    unsafe {
        asm!(
            "lea {sum:e}, [{a:r} + {b:r}]",
            a = in(reg) a,
            b = in(reg) b,
            sum = lateout(reg) sum,
            options(pure, nomem, nostack, preserves_flags),
        )
    };
    sum
}

/// `cpuid` writes `rbx`, which no operand can have, so the text keeps it.
fn vendor() -> [u8; 12] {
    let (b, c, d): (u32, u32, u32);
    unsafe {
        asm!(
            "mov {kept:r}, rbx",
            "cpuid",
            "xchg {kept:r}, rbx",
            kept = out(reg) b,
            inout("eax") 0 => _,
            out("ecx") c,
            out("edx") d,
            options(nostack, preserves_flags),
        )
    };
    let mut text = [0; 12];
    for (part, word) in [b, d, c].iter().enumerate() {
        for (at, byte) in word.to_le_bytes().iter().enumerate() {
            text[part * 4 + at] = *byte;
        }
    }
    text
}

fn ticks() -> u64 {
    let (low, high): (u32, u32);
    unsafe { asm!("lfence", "rdtsc", out("eax") low, out("edx") high, options(nomem, nostack)) };
    ((high as u64) << 32) | low as u64
}

fn process_id() -> u32 {
    let result: isize;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") 39isize => result,
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        )
    };
    result as u32
}

fn write(text: &[u8]) -> isize {
    let result: isize;
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") 1isize => result,
            in("rdi") 1,
            in("rsi") text.as_ptr(),
            in("rdx") text.len(),
            out("rcx") _,
            out("r11") _,
            options(nostack, readonly),
        )
    };
    result
}

/// A loop with a label of its own, in AT&T's syntax as well.
fn sum_to(count: u64) -> (u64, u64) {
    let (mut intel, mut att) = (0u64, 0u64);
    unsafe {
        asm!(
            "2:",
            "add {sum}, {left}",
            "dec {left}",
            "jnz 2b",
            sum = inout(reg) intel,
            left = inout(reg) count => _,
            options(nomem, nostack),
        );
        asm!(
            "3: addq {left}, {sum}; subq ${one}, {left}; jnz 3b",
            sum = inout(reg) att,
            left = inout(reg) count => _,
            one = const 1,
            options(att_syntax, nomem, nostack),
        );
    }
    (intel, att)
}

/// The caller's values are still there after the assembly overwrote the registers that a function keeps.
fn keeps(values: [u64; 8]) -> u64 {
    let [a, b, c, d, e, f, g, h] = values;
    unsafe {
        asm!(
            "push rbx",
            "mov rbx, -1",
            "mov r12, -1",
            "mov r13, -1",
            "mov r14, -1",
            "mov r15, -1",
            "pop rbx",
            out("r12") _,
            out("r13") _,
            out("r14") _,
            out("r15") _,
        )
    };
    a + b * 3 + c * 5 + d * 7 + e * 11 + f * 13 + g * 17 + h * 19
}

struct Pair {
    first: u16,
    second: (u8, i32),
}

macro_rules! rotate {
    ($value:expr, $by:literal, $place:ident) => {
        asm!("rol {0:e}, {1}", inout(reg) $value => $place, const $by, options(pure, nomem, nostack))
    };
}

fn main() {
    println!("{} {}", add(2, 40), add(u64::MAX, 2));
    println!("{} {}", add_split(3_000_000_000, 1_294_967_300), add_split(1, 2));
    println!("{}", vendor().iter().all(|it| it.is_ascii_graphic() || *it == b' '));
    let (first, second) = (ticks(), ticks());
    println!("{}", first < second && first != 0);
    println!("{}", process_id() == std::process::id());
    println!("{}", write(b"written by syscall\n"));
    println!("{:?} {:?}", sum_to(10), sum_to(1));

    let mut total = 0;
    for it in 0..4 {
        total += keeps([it, 2, 3, 4, 5, 6, 7, 8]);
    }
    println!("{total}");

    let mut pair = Pair { first: 0xff00, second: (0x0f, -5) };
    unsafe {
        asm!("xchg {0:l}, {0:h}", inout(reg_abcd) pair.first, options(pure, nomem, nostack));
        asm!("shl {}, 4", inout(reg_byte) pair.second.0, options(pure, nomem, nostack));
        asm!("neg {:e}", inout(reg) pair.second.1, options(pure, nomem, nostack));
    }
    println!("{:#x} {:#x} {}", pair.first, pair.second.0, pair.second.1);

    // The assembly writes a variable through its address, and reads what was stored just before.
    let (mut cell, seen): (u64, u64);
    cell = 7;
    unsafe {
        asm!("mov {seen}, [{at}]", "mov qword ptr [{at}], 11", at = in(reg) &raw mut cell, seen = out(reg) seen);
    }
    println!("{cell} {seen}");

    let (low, carry): (u8, u8);
    unsafe {
        asm!("add al, cl", "setc {}", out(reg_byte) carry, inout("al") 200u8 => low, in("cl") 100i8, options(nomem));
    }
    println!("{low} {carry}");

    let rotated: u32;
    unsafe { rotate!(0x8000_0001u32, 4, rotated) };
    println!("{rotated:#x}");

    let (bits, pointer): (f64, *const u8);
    let text = "guizo";
    unsafe {
        asm!("btr {}, 63", inout(reg) -2.5f64 => bits);
        asm!("inc {}", inout(reg) text.as_ptr() => pointer);
        println!("{bits} {}", *pointer as char);
        // It overwrites what C's functions may.
        asm!("xor eax, eax", "nop /* {{}} */", out("rax") _, out("xmm0") _, clobber_abi("C"));
        core::arch::asm!("");
    }
    println!("{}", (1..=3).map(|it| add(it, it)).sum::<u64>());
}
