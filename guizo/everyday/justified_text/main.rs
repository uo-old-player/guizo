//! Sets each paragraph of the input in lines of 40 characters that are straight on both sides.
// By shipsfromrio.

use std::io::Read;

const WIDTH: usize = 40;

/// Cuts a word that is wider than a line into pieces that fit, between characters and not bytes.
fn pieces(word: &str) -> Vec<String> {
    let letters: Vec<char> = word.chars().collect();
    letters.chunks(WIDTH).map(|piece| piece.iter().collect()).collect()
}

/// Puts on each line as many words as fit with one space between two.
fn wrap(paragraph: &str) -> Vec<Vec<String>> {
    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut line: Vec<String> = Vec::new();
    let mut used = 0;
    for word in paragraph.split_whitespace().flat_map(pieces) {
        let length = word.chars().count();
        if !line.is_empty() && used + 1 + length > WIDTH {
            lines.push(std::mem::take(&mut line));
            used = 0;
        }
        used += length + usize::from(!line.is_empty());
        line.push(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Shares the free room between the gaps, and gives the gaps on the left what is left over.
fn justify(words: &[String]) -> String {
    let gaps = words.len().saturating_sub(1);
    if gaps == 0 {
        return words.concat();
    }
    let letters: usize = words.iter().map(|word| word.chars().count()).sum();
    let room = WIDTH - letters;
    let mut line = String::new();
    for (k, word) in words.iter().enumerate() {
        let spaces = if k < gaps { room / gaps + usize::from(k < room % gaps) } else { 0 };
        let wide = word.chars().count() + spaces;
        line.push_str(&format!("{word:<wide$}"));
    }
    line
}

/// The paragraphs of a text, which blank lines keep apart.
fn paragraphs(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines
        .split(|line| line.is_empty())
        .filter(|block| !block.is_empty())
        .map(|block| block.join(" "))
        .collect()
}

fn main() {
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        println!("the input is not text");
        return;
    }
    for (number, paragraph) in paragraphs(&input).iter().enumerate() {
        if number > 0 {
            println!();
        }
        let lines = wrap(paragraph);
        for (k, words) in lines.iter().enumerate() {
            if k + 1 < lines.len() {
                println!("{}", justify(words));
            } else {
                println!("{}", words.join(" "));
            }
        }
    }
}
