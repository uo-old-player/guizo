//! Prints the value of the expression in each line, or what is wrong and at which character.
// By shipsfromrio.

use std::error::Error;
use std::fmt;
use std::io::BufRead;
use std::iter::Peekable;
use std::str::Chars;

/// How many parentheses and signs may stand inside one another.
const DEEPEST: usize = 100;

#[derive(Debug)]
enum Fault {
    Missing { wanted: &'static str, at: usize },
    Unexpected { found: char, at: usize },
    DividedByZero { at: usize },
    TooLarge { at: usize },
    TooDeep { at: usize },
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Missing { wanted, at } => write!(f, "{wanted} is missing at character {at}"),
            Fault::Unexpected { found, at } => write!(f, "unexpected {found:?} at character {at}"),
            Fault::DividedByZero { at } => write!(f, "division by zero at character {at}"),
            Fault::TooLarge { at } => write!(f, "the number is too large at character {at}"),
            Fault::TooDeep { at } => write!(f, "nested too deep at character {at}"),
        }
    }
}

impl Error for Fault {}

struct Reader<'a> {
    rest: Peekable<Chars<'a>>,
    taken: usize,
    depth: usize,
}

impl Reader<'_> {
    /// The next character that is not a space, without taking it.
    fn peek(&mut self) -> Option<char> {
        while self.rest.next_if(|c| c.is_whitespace()).is_some() {
            self.taken += 1;
        }
        self.rest.peek().copied()
    }

    /// Takes the next character and says where it stands, counting from 1.
    fn take(&mut self) -> usize {
        self.rest.next();
        self.taken += 1;
        self.taken
    }

    fn sum(&mut self) -> Result<i64, Fault> {
        let mut value = self.product()?;
        while let Some(sign @ ('+' | '-')) = self.peek() {
            let at = self.take();
            let other = self.product()?;
            let result = if sign == '+' { value.checked_add(other) } else { value.checked_sub(other) };
            value = result.ok_or(Fault::TooLarge { at })?;
        }
        Ok(value)
    }

    /// Whole numbers only: a division drops what is left over.
    fn product(&mut self) -> Result<i64, Fault> {
        let mut value = self.factor()?;
        while let Some(sign @ ('*' | '/')) = self.peek() {
            let at = self.take();
            let other = self.factor()?;
            if sign == '/' && other == 0 {
                return Err(Fault::DividedByZero { at });
            }
            let result = if sign == '*' { value.checked_mul(other) } else { value.checked_div(other) };
            value = result.ok_or(Fault::TooLarge { at })?;
        }
        Ok(value)
    }

    fn factor(&mut self) -> Result<i64, Fault> {
        let next = self.peek();
        let at = self.taken + 1;
        match next {
            Some('-' | '(') if self.depth == DEEPEST => Err(Fault::TooDeep { at }),
            Some('-') => {
                self.take();
                self.depth += 1;
                let value = self.factor()?;
                self.depth -= 1;
                value.checked_neg().ok_or(Fault::TooLarge { at })
            }
            Some('(') => {
                self.take();
                self.depth += 1;
                let value = self.sum()?;
                self.depth -= 1;
                if self.peek() != Some(')') {
                    return Err(Fault::Missing { wanted: "a ')'", at: self.taken + 1 });
                }
                self.take();
                Ok(value)
            }
            Some(c) if c.is_ascii_digit() => self.number(),
            Some(found) => Err(Fault::Unexpected { found, at }),
            None => Err(Fault::Missing { wanted: "a number", at }),
        }
    }

    fn number(&mut self) -> Result<i64, Fault> {
        let mut value: i64 = 0;
        while let Some(digit) = self.rest.peek().and_then(|c| c.to_digit(10)) {
            let at = self.take();
            value = value
                .checked_mul(10)
                .and_then(|v| v.checked_add(i64::from(digit)))
                .ok_or(Fault::TooLarge { at })?;
        }
        Ok(value)
    }
}

fn evaluate(line: &str) -> Result<i64, Fault> {
    let mut reader = Reader { rest: line.chars().peekable(), taken: 0, depth: 0 };
    let value = reader.sum()?;
    match reader.peek() {
        None => Ok(value),
        Some(found) => Err(Fault::Unexpected { found, at: reader.taken + 1 }),
    }
}

/// Answers each line. A fault in a line is printed; a fault of the input ends the reading.
fn run() -> Result<(), Box<dyn Error>> {
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        match evaluate(&line) {
            Ok(value) => println!("{line} = {value}"),
            Err(fault) => println!("{line} : {fault}"),
        }
    }
    Ok(())
}

fn main() {
    if let Err(why) = run() {
        println!("the input cannot be read: {why}");
    }
}
