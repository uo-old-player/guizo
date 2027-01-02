//! Adds three adaptors to every iterator: pairs(), every(n) and until_repeated(). Shows them on numbers and on words, and checks the edge cases.
// By rr-develop.

use std::fmt::Debug;

trait Each: Iterator + Sized {
    /// Overlapping pairs of neighbours: (1, 2), (2, 3), and so on. A last item without a partner is dropped.
    fn pairs(self) -> impl Iterator<Item = (Self::Item, Self::Item)>
    where
        Self::Item: Clone,
    {
        Pairs {
            iter: self.fuse(),
            previous: None,
        }
    }

    fn every(self, step: usize) -> impl Iterator<Item = Self::Item> {
        Every {
            iter: self.fuse(),
            step,
            wait: 0,
        }
    }

    fn until_repeated<K, F>(self, key: F) -> impl Iterator<Item = Self::Item>
    where
        K: PartialEq,
        F: FnMut(&Self::Item) -> K,
    {
        UntilRepeated {
            iter: self.fuse(),
            key,
            seen: Vec::new(),
            done: false,
        }
    }
}

impl<I: Iterator> Each for I {}

struct Pairs<I: Iterator> {
    iter: I,
    previous: Option<I::Item>,
}

impl<I: Iterator> Iterator for Pairs<I>
where
    I::Item: Clone,
{
    type Item = (I::Item, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        let previous = match self.previous.take() {
            Some(previous) => previous,
            None => self.iter.next()?,
        };
        let current = self.iter.next()?;
        self.previous = Some(current.clone());
        Some((previous, current))
    }
}

struct Every<I> {
    iter: I,
    step: usize,
    wait: usize,
}

impl<I: Iterator> Iterator for Every<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        if self.step == 0 {
            return None;
        }
        loop {
            let item = self.iter.next()?;
            if self.wait == 0 {
                self.wait = self.step - 1;
                return Some(item);
            }
            self.wait -= 1;
        }
    }
}

struct UntilRepeated<I, K, F> {
    iter: I,
    key: F,
    seen: Vec<K>,
    done: bool,
}

impl<I, K, F> Iterator for UntilRepeated<I, K, F>
where
    I: Iterator,
    K: PartialEq,
    F: FnMut(&I::Item) -> K,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        if self.done {
            return None;
        }
        let item = self.iter.next()?;
        let key = (self.key)(&item);
        if self.seen.contains(&key) {
            self.done = true;
            return None;
        }
        self.seen.push(key);
        Some(item)
    }
}

fn show<T: Debug>(label: &str, items: impl Iterator<Item = T>) {
    let shown: Vec<String> = items.map(|item| format!("{item:?}")).collect();
    println!("{label}: [{}]", shown.join(", "));
}

fn main() {
    show("numbers", 1..=7);
    show("pairs of numbers", (1..=7).pairs());
    show("every 3rd number", (1..=7).every(3));
    show(
        "numbers until a remainder repeats",
        (1..=20).until_repeated(|n| n % 4),
    );

    let words = "the quick brown fox jumps over the lazy dog";
    show("words", words.split_whitespace());
    show("pairs of words", words.split_whitespace().pairs());
    show("every 2nd word", words.split_whitespace().every(2));
    show(
        "words until a length repeats",
        words.split_whitespace().until_repeated(|w| w.len()),
    );

    assert_eq!(std::iter::empty::<i32>().pairs().count(), 0);
    assert_eq!((1..=1).pairs().count(), 0);
    assert_eq!(
        (1..=4).pairs().collect::<Vec<_>>(),
        vec![(1, 2), (2, 3), (3, 4)]
    );
    assert_eq!((1..=3).pairs().last(), Some((2, 3)));
    assert_eq!((1..=5).every(0).count(), 0);
    assert_eq!((1..=5).every(1).count(), 5);
    assert_eq!((1..=5).every(2).collect::<Vec<_>>(), vec![1, 3, 5]);
    assert_eq!((1..=3).every(usize::MAX).collect::<Vec<_>>(), vec![1]);
    assert_eq!(std::iter::empty::<i32>().every(3).count(), 0);
    assert_eq!(
        [1, 2, 1, 3]
            .into_iter()
            .until_repeated(|x| *x)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
    let mut ended = [1, 2, 1, 3].into_iter().until_repeated(|x| *x);
    assert_eq!(ended.by_ref().count(), 2);
    assert_eq!(ended.next(), None);
    println!("edge cases: ok");
}
