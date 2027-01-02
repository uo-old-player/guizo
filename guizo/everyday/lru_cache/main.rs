//! A cache of three values that forgets the one that was used the longest ago.
// By shipsfromrio.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::BufRead;
use std::rc::{Rc, Weak};

const ROOM: usize = 3;

type Link = Rc<RefCell<Entry>>;

/// One value, in a list from the newest to the oldest. It owns the next one and only sees the one before.
struct Entry {
    key: String,
    value: String,
    newer: Option<Weak<RefCell<Entry>>>,
    older: Option<Link>,
}

// Says when an entry really goes, which shows that no other part of the list still holds it.
impl Drop for Entry {
    fn drop(&mut self) {
        println!("  freed {}", self.key);
    }
}

#[derive(Default)]
struct Cache {
    by_key: HashMap<String, Link>,
    newest: Option<Link>,
    oldest: Option<Weak<RefCell<Entry>>>,
}

impl Cache {
    /// Takes an entry out of the list and joins its two neighbours.
    fn unlink(&mut self, entry: &Link) {
        let newer = entry.borrow_mut().newer.take().and_then(|link| link.upgrade());
        let older = entry.borrow_mut().older.take();
        match &older {
            Some(older) => older.borrow_mut().newer = newer.as_ref().map(Rc::downgrade),
            None => self.oldest = newer.as_ref().map(Rc::downgrade),
        }
        match newer {
            Some(newer) => newer.borrow_mut().older = older,
            None => self.newest = older,
        }
    }

    fn push_newest(&mut self, entry: Link) {
        match self.newest.take() {
            Some(second) => {
                second.borrow_mut().newer = Some(Rc::downgrade(&entry));
                entry.borrow_mut().older = Some(second);
            }
            None => self.oldest = Some(Rc::downgrade(&entry)),
        }
        self.newest = Some(entry);
    }

    fn get(&mut self, key: &str) -> Option<String> {
        let entry = Rc::clone(self.by_key.get(key)?);
        self.unlink(&entry);
        self.push_newest(Rc::clone(&entry));
        let value = entry.borrow().value.clone();
        Some(value)
    }

    /// Takes the oldest entry out of the cache.
    fn forget_oldest(&mut self) -> Option<Link> {
        let entry = self.oldest.as_ref()?.upgrade()?;
        self.unlink(&entry);
        self.by_key.remove(&entry.borrow().key);
        Some(entry)
    }

    fn put(&mut self, key: &str, value: &str) {
        if let Some(entry) = self.by_key.get(key).map(Rc::clone) {
            entry.borrow_mut().value = value.to_string();
            self.unlink(&entry);
            self.push_newest(entry);
            return;
        }
        if self.by_key.len() == ROOM
            && let Some(out) = self.forget_oldest()
        {
            println!("  pushes out {}", out.borrow().key);
        }
        let entry = Rc::new(RefCell::new(Entry {
            key: key.to_string(),
            value: value.to_string(),
            newer: None,
            older: None,
        }));
        self.by_key.insert(key.to_string(), Rc::clone(&entry));
        self.push_newest(entry);
    }
}

// Empties the cache from the oldest on, so that the entries go in an order that is always the same.
impl Drop for Cache {
    fn drop(&mut self) {
        println!("the cache closes");
        while self.forget_oldest().is_some() {}
    }
}

fn main() {
    let mut cache = Cache::default();
    for (number, line) in std::io::stdin().lock().lines().enumerate() {
        let Ok(line) = line else {
            println!("line {} cannot be read", number + 1);
            break;
        };
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            ["put", key, value] => {
                println!("put {key} {value}");
                cache.put(key, value);
            }
            ["get", key] => match cache.get(key) {
                Some(value) => println!("get {key}: {value}"),
                None => println!("get {key}: not here"),
            },
            [] => {}
            _ => println!("line {}: not `put KEY VALUE` and not `get KEY`", number + 1),
        }
    }
}
