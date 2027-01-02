//! Prints what changed between two texts, line by line, with ` `, `-` or `+` before each line.
// By shipsfromrio.

use std::io::Read;

/// For each pair of places, how many lines the two rests of the texts have in common, in order.
fn table(old: &[&str], new: &[&str]) -> Vec<Vec<usize>> {
    let mut common = vec![vec![0; new.len() + 1]; old.len() + 1];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i][j] = if old[i] == new[j] {
                common[i + 1][j + 1] + 1
            } else {
                common[i + 1][j].max(common[i][j + 1])
            };
        }
    }
    common
}

/// Walks the table and keeps every line that the longest common part has.
fn diff(old: &[&str], new: &[&str]) -> Vec<(char, String)> {
    let common = table(old, new);
    let (mut i, mut j) = (0, 0);
    let mut changes = Vec::new();
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            changes.push((' ', old[i].to_string()));
            i += 1;
            j += 1;
        } else if i < old.len() && (j == new.len() || common[i + 1][j] >= common[i][j + 1]) {
            changes.push(('-', old[i].to_string()));
            i += 1;
        } else {
            changes.push(('+', new[j].to_string()));
            j += 1;
        }
    }
    changes
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("the input is not text");
        return;
    }
    // A line `===` begins the next pair of texts.
    let lines: Vec<&str> = input.lines().collect();
    for (number, pair) in lines.split(|&line| line == "===").enumerate() {
        println!("pair {}", number + 1);
        let Some(middle) = pair.iter().position(|&line| line == "---") else {
            println!("no line `---` between two texts");
            continue;
        };
        let (old, new) = (&pair[..middle], &pair[middle + 1..]);
        let changes = diff(old, new);
        for (mark, line) in &changes {
            println!("{mark}{line}");
        }
        let count = |wanted| changes.iter().filter(|change| change.0 == wanted).count();
        println!("{} kept, {} removed, {} added", count(' '), count('-'), count('+'));
    }
}
