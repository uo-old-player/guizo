// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! Connections, or other things that cost time to make, that the tasks of one thread share.
//!
//! There are never more than `most`, in use and at rest together. A task that finds none waits in line, for `wait` at
//! most, and a task that stops waiting gives its turn to the next one. What was at rest for longer than `rest` is not
//! used again, since the other side may have closed it.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::future::Future;
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};
use std::time::{Duration, Instant};

/// The limits of a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The most that are open at one time, and one at least.
    pub most: usize,
    /// How long a task waits for its turn.
    pub wait: Duration,
    /// How long one may be at rest and still be used again.
    pub rest: Duration,
}

/// Why there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PoolError<E> {
    /// The turn did not come within `wait`.
    TimedOut,
    /// The pool was closed.
    Closed,
    /// The function that makes one failed.
    Make(E),
}

impl<E: std::fmt::Display> std::fmt::Display for PoolError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PoolError::TimedOut => f.write_str("the pool had none free in time"),
            PoolError::Closed => f.write_str("the pool is closed"),
            PoolError::Make(error) => error.fmt(f),
        }
    }
}

impl<E: std::fmt::Debug + std::fmt::Display> std::error::Error for PoolError<E> {}

struct Waiter {
    turn: Cell<bool>,
    waker: RefCell<Option<Waker>>,
}

struct State<T> {
    /// The ones at rest, each with the time at which it came back. The last one back is the first one out.
    resting: Vec<(T, Instant)>,
    /// The turns given: one for each that is in use or is being made.
    turns: usize,
    line: VecDeque<Rc<Waiter>>,
    closed: bool,
}

struct Shared<T> {
    config: Config,
    state: RefCell<State<T>>,
}

impl<T> Shared<T> {
    /// A turn ends. The first in line has it next.
    fn end_turn(&self) {
        let mut state = self.state.borrow_mut();
        let Some(next) = state.line.pop_front() else {
            state.turns -= 1;
            return;
        };
        drop(state);
        next.turn.set(true);
        let waker = next.waker.borrow_mut().take();
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

/// The pool. A clone is the same pool.
pub struct Pool<T> {
    shared: Rc<Shared<T>>,
}

impl<T> Clone for Pool<T> {
    fn clone(&self) -> Pool<T> {
        Pool { shared: self.shared.clone() }
    }
}

impl<T> Pool<T> {
    pub fn new(config: Config) -> Pool<T> {
        let config = Config { most: config.most.max(1), ..config };
        let state = State { resting: Vec::new(), turns: 0, line: VecDeque::new(), closed: false };
        Pool { shared: Rc::new(Shared { config, state: RefCell::new(state) }) }
    }

    /// One that is at rest, or a new one from `make` if none is. It goes back to the pool when what this gives is
    /// dropped. `wait` is about the turn, and not about the time that `make` takes.
    pub async fn get<E, F: Future<Output = Result<T, E>>>(&self, make: impl FnOnce() -> F) -> Result<Held<T>, PoolError<E>> {
        let line = InLine { shared: self.shared.clone(), waiter: None };
        let turn = match runtime::timeout(self.shared.config.wait, line).await {
            Ok(Some(turn)) => turn,
            Ok(None) => return Err(PoolError::Closed),
            Err(_) => return Err(PoolError::TimedOut),
        };
        let value = match self.rested() {
            Some(value) => value,
            None => make().await.map_err(PoolError::Make)?,
        };
        Ok(Held { value: Some(value), broken: false, turn })
    }

    /// The last one that came back, if it was not at rest for too long. The older ones are then too old as well, and
    /// they are dropped after the state is let go, since a value may use the pool as it is dropped.
    fn rested(&self) -> Option<T> {
        let mut state = self.shared.state.borrow_mut();
        let (value, since) = state.resting.pop()?;
        if runtime::now().saturating_duration_since(since) <= self.shared.config.rest {
            return Some(value);
        }
        let old = std::mem::take(&mut state.resting);
        drop(state);
        drop(old);
        drop(value);
        None
    }

    /// Drops those at rest, and gives `Closed` to everyone in line and everyone who comes. One in use is dropped when
    /// it comes back.
    pub fn close(&self) {
        let mut state = self.shared.state.borrow_mut();
        state.closed = true;
        let resting = std::mem::take(&mut state.resting);
        let line = std::mem::take(&mut state.line);
        drop(state);
        drop(resting);
        for waiter in line {
            let waker = waiter.waker.borrow_mut().take();
            if let Some(waker) = waker {
                waker.wake();
            }
        }
    }

    /// How many are in use or being made, and how many are at rest.
    pub fn open(&self) -> (usize, usize) {
        let state = self.shared.state.borrow();
        (state.turns, state.resting.len())
    }
}

/// A turn that is held. It ends when this is dropped, whatever happened.
struct Turn<T> {
    shared: Rc<Shared<T>>,
}

impl<T> Drop for Turn<T> {
    fn drop(&mut self) {
        self.shared.end_turn();
    }
}

/// Waits for a turn, or gives nothing if the pool is closed.
struct InLine<T> {
    shared: Rc<Shared<T>>,
    waiter: Option<Rc<Waiter>>,
}

impl<T> Future for InLine<T> {
    type Output = Option<Turn<T>>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Turn<T>>> {
        let this = self.get_mut();
        if let Some(waiter) = &this.waiter {
            if waiter.turn.get() {
                this.waiter = None;
                return Poll::Ready(Some(Turn { shared: this.shared.clone() }));
            }
        }
        let mut state = this.shared.state.borrow_mut();
        if state.closed {
            return Poll::Ready(None);
        }
        if let Some(waiter) = &this.waiter {
            *waiter.waker.borrow_mut() = Some(cx.waker().clone());
            return Poll::Pending;
        }
        if state.turns < this.shared.config.most {
            state.turns += 1;
            drop(state);
            return Poll::Ready(Some(Turn { shared: this.shared.clone() }));
        }
        let waiter = Rc::new(Waiter { turn: Cell::new(false), waker: RefCell::new(Some(cx.waker().clone())) });
        state.line.push_back(waiter.clone());
        drop(state);
        this.waiter = Some(waiter);
        Poll::Pending
    }
}

impl<T> Drop for InLine<T> {
    fn drop(&mut self) {
        let Some(waiter) = self.waiter.take() else { return };
        if waiter.turn.get() {
            // The turn came, and nobody took it.
            self.shared.end_turn();
        } else {
            self.shared.state.borrow_mut().line.retain(|it| !Rc::ptr_eq(it, &waiter));
        }
    }
}

/// One of the pool, for as long as this is held.
pub struct Held<T> {
    /// There until this is dropped.
    value: Option<T>,
    broken: bool,
    turn: Turn<T>,
}

impl<T> Held<T> {
    /// It does not go back to the pool: the connection failed, or an answer was left unread in it.
    pub fn discard(mut self) {
        self.broken = true;
    }
}

impl<T> Deref for Held<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.value.as_ref().expect("a value until it is dropped")
    }
}

impl<T> DerefMut for Held<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.value.as_mut().expect("a value until it is dropped")
    }
}

impl<T> Drop for Held<T> {
    fn drop(&mut self) {
        // The turn ends after this, so whoever has it next finds the value at rest.
        let Some(value) = self.value.take() else { return };
        if self.broken || std::thread::panicking() {
            return;
        }
        let now = runtime::now();
        let mut state = self.turn.shared.state.borrow_mut();
        if state.closed {
            drop(state);
            drop(value);
        } else {
            state.resting.push((value, now));
        }
    }
}
