//! Prints the calendar of each year of the input, three months side by side, the weeks from Monday.
// By shipsfromrio.

use std::io::BufRead;

const MONTHS: [(&str, u32); 12] = [
    ("January", 31),
    ("February", 28),
    ("March", 31),
    ("April", 30),
    ("May", 31),
    ("June", 30),
    ("July", 31),
    ("August", 31),
    ("September", 30),
    ("October", 31),
    ("November", 30),
    ("December", 31),
];
const DAYS: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
/// Seven days of two characters and the six spaces between them.
const WIDE: usize = 20;
/// The first whole year of the calendar that we use today.
const FIRST: u32 = 1583;
const LAST: u32 = 9999;

fn is_leap(year: u32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// The day of the week on which the year begins, 0 for Monday.
fn first_day(year: u32) -> u32 {
    let before = year - 1;
    (before + before / 4 - before / 100 + before / 400) % 7
}

/// A month as eight lines of the same width: its name, the days of the week and six weeks.
fn month(name: &str, days: u32, start: u32) -> Vec<String> {
    let mut lines = vec![format!("{name:^WIDE$}"), DAYS.join(" ")];
    let mut cells = vec![String::from("  "); start as usize];
    cells.extend((1..=days).map(|day| format!("{day:>2}")));
    cells.resize(6 * 7, String::from("  "));
    lines.extend(cells.chunks(7).map(|week| week.join(" ")));
    lines
}

fn print_year(year: u32) {
    let mut start = first_day(year);
    let mut months = Vec::new();
    for (k, (name, days)) in MONTHS.into_iter().enumerate() {
        let days = days + u32::from(k == 1 && is_leap(year));
        months.push(month(name, days, start));
        start = (start + days) % 7;
    }
    let width = 3 * WIDE + 2 * 3;
    println!("{}", format!("{year:^width$}").trim_end());
    for three in months.chunks(3) {
        println!();
        let [left, middle, right] = three else {
            continue;
        };
        for ((a, b), c) in left.iter().zip(middle).zip(right) {
            let line = format!("{a}   {b}   {c}");
            if !line.trim().is_empty() {
                println!("{}", line.trim_end());
            }
        }
    }
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else {
            println!("the input is not text");
            return;
        };
        let asked = line.trim();
        match asked.parse::<u32>() {
            Ok(year) if (FIRST..=LAST).contains(&year) => print_year(year),
            Ok(year) => println!("{year}: only the years from {FIRST} to {LAST}"),
            Err(why) => println!("{asked:?} is not a year: {why}"),
        }
    }
}
