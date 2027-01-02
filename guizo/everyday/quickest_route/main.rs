//! Reads two-way streets and pairs of places, and prints the quickest way between each pair.
// By shipsfromrio.

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};
use std::io::Read;

/// A place that can be reached, and in how many minutes.
#[derive(PartialEq, Eq)]
struct Reached {
    minutes: u64,
    place: String,
}

impl Ord for Reached {
    fn cmp(&self, other: &Self) -> Ordering {
        self.minutes.cmp(&other.minutes).then_with(|| self.place.cmp(&other.place))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Default)]
struct City {
    streets: HashMap<String, Vec<(String, u64)>>,
}

impl City {
    fn add(&mut self, from: &str, to: &str, minutes: u64) {
        self.streets.entry(from.to_string()).or_default().push((to.to_string(), minutes));
        self.streets.entry(to.to_string()).or_default().push((from.to_string(), minutes));
    }

    /// The minutes and the places of the quickest way, if there is one.
    fn quickest(&self, start: &str, end: &str) -> Option<(u64, Vec<String>)> {
        let mut best: HashMap<&str, u64> = HashMap::from([(start, 0)]);
        let mut before: HashMap<&str, &str> = HashMap::new();
        let mut waiting = BinaryHeap::from([Reverse(Reached { minutes: 0, place: start.to_string() })]);
        while let Some(Reverse(Reached { minutes, place })) = waiting.pop() {
            if place == end {
                let mut way = vec![place.clone()];
                let mut here = place.as_str();
                while let Some(&previous) = before.get(here) {
                    way.push(previous.to_string());
                    here = previous;
                }
                way.reverse();
                return Some((minutes, way));
            }
            let Some((name, streets)) = self.streets.get_key_value(&place) else {
                continue;
            };
            // A place waits once for each time a quicker way to it was found. Only the quickest counts.
            if best.get(name.as_str()).is_some_and(|&known| known < minutes) {
                continue;
            }
            for (next, length) in streets {
                let total = minutes.saturating_add(*length);
                if best.get(next.as_str()).is_none_or(|&known| total < known) {
                    best.insert(next, total);
                    before.insert(next, name);
                    waiting.push(Reverse(Reached { minutes: total, place: next.clone() }));
                }
            }
        }
        None
    }

    fn answer(&self, start: &str, end: &str) -> String {
        for place in [start, end] {
            if !self.streets.contains_key(place) {
                return format!("{start} to {end}: no street leads to {place}");
            }
        }
        match self.quickest(start, end) {
            Some((minutes, way)) => format!("{start} to {end}: {minutes} minutes, by {}", way.join(", ")),
            None => format!("{start} to {end}: there is no way"),
        }
    }
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("the input is not text");
        return;
    }
    let mut city = City::default();
    // A blank line ends the streets and begins the questions.
    let mut asking = false;
    for (number, line) in input.lines().enumerate() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match (asking, words.as_slice()) {
            (false, []) => asking = true,
            (false, [from, to, minutes]) => match minutes.parse::<u32>() {
                Ok(minutes) => city.add(from, to, u64::from(minutes)),
                Err(why) => println!("line {}: {minutes:?} is not a number of minutes ({why})", number + 1),
            },
            (true, []) => {}
            (true, [start, end]) => println!("{}", city.answer(start, end)),
            (false, _) => println!("line {}: a street is FROM TO MINUTES", number + 1),
            (true, _) => println!("line {}: a question is FROM TO", number + 1),
        }
    }
}
