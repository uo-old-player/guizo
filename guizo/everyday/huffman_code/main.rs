//! Makes a Huffman code for each line of the input, writes the line in bits and reads it back.
// By shipsfromrio.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
use std::io::BufRead;

enum Tree {
    Leaf(char),
    Fork(Box<Tree>, Box<Tree>),
}

/// A tree that still waits to be joined to another, with the count of the characters in it.
struct Part {
    count: usize,
    age: usize,
    tree: Tree,
}

// The heap hands out the greatest first, so the rarer part is the greater, and then the older one.
impl Ord for Part {
    fn cmp(&self, other: &Self) -> Ordering {
        other.count.cmp(&self.count).then(other.age.cmp(&self.age))
    }
}

impl PartialOrd for Part {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Part {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Part {}

fn grow(counts: &BTreeMap<char, usize>) -> Option<Tree> {
    let mut parts: BinaryHeap<Part> = counts
        .iter()
        .enumerate()
        .map(|(age, (&letter, &count))| Part { count, age, tree: Tree::Leaf(letter) })
        .collect();
    let mut age = parts.len();
    loop {
        let first = parts.pop()?;
        let Some(second) = parts.pop() else {
            return Some(first.tree);
        };
        let tree = Tree::Fork(Box::new(first.tree), Box::new(second.tree));
        parts.push(Part { count: first.count + second.count, age, tree });
        age += 1;
    }
}

/// Writes down the way to each leaf: 0 to the left, 1 to the right.
fn codes(tree: &Tree, way: String, found: &mut BTreeMap<char, String>) {
    match tree {
        // A text with one character only has a tree with no fork, and it still needs a bit.
        Tree::Leaf(letter) => {
            found.insert(*letter, if way.is_empty() { "0".to_string() } else { way });
        }
        Tree::Fork(left, right) => {
            codes(left, way.clone() + "0", found);
            codes(right, way + "1", found);
        }
    }
}

fn decode(tree: &Tree, bits: &str) -> Option<String> {
    let mut text = String::new();
    let mut here = tree;
    let mut halfway = false;
    for bit in bits.chars() {
        if let Tree::Fork(left, right) = here {
            here = if bit == '0' { left } else { right };
        }
        halfway = true;
        if let Tree::Leaf(letter) = here {
            text.push(*letter);
            here = tree;
            halfway = false;
        }
    }
    // Bits that stop before a leaf are not a whole text.
    (!halfway).then_some(text)
}

fn show(line: &str) {
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    for letter in line.chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }
    let Some(tree) = grow(&counts) else {
        println!("nothing to code");
        return;
    };
    let mut found = BTreeMap::new();
    codes(&tree, String::new(), &mut found);
    let mut letters: Vec<(char, usize)> = counts.into_iter().collect();
    letters.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (letter, count) in &letters {
        println!("{letter:?} {count:>3} {}", found[letter]);
    }
    let bits: String = line.chars().map(|letter| found[&letter].as_str()).collect();
    println!("{} bits for {} bytes", bits.len(), line.len());
    println!("{bits}");
    match decode(&tree, &bits) {
        Some(text) => println!("back: {text}"),
        None => println!("the bits do not end where a character ends"),
    }
}

fn main() {
    for (number, line) in std::io::stdin().lock().lines().enumerate() {
        match line {
            Ok(line) => {
                println!("line {}", number + 1);
                show(&line);
            }
            Err(why) => {
                println!("line {} cannot be read: {why}", number + 1);
                return;
            }
        }
    }
}
