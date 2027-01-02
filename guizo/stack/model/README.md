# Every state of a design

`model` goes through every state that a design can reach, and shows the shortest way to one that breaks a promise. You say how the thing starts, what can happen next, and what has to hold. An order of events that a test meets once in a million runs is met here for sure.

Two people take 5 from an account that has 10. Each looks at what is there, and then writes what is left:

```rust
use model::{Model, Promises, check};

/// Two people take 5 from one account. Each looks at what is there, and then writes what is left.
struct Account;

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Now {
    money: i32,
    seen: [Option<i32>; 2],
    paid: [bool; 2],
}

#[derive(Debug)]
enum Step {
    Look(usize),
    Take(usize),
}

impl Model for Account {
    type State = Now;
    type Step = Step;
    fn starts(&self) -> Vec<Now> {
        vec![Now { money: 10, seen: [None; 2], paid: [false; 2] }]
    }
    fn steps(&self, _: &Now, steps: &mut Vec<Step>) {
        steps.extend([Step::Look(0), Step::Take(0), Step::Look(1), Step::Take(1)]);
    }
    fn after(&self, now: &Now, step: &Step) -> Option<Now> {
        let mut next = now.clone();
        match *step {
            Step::Look(who) if now.seen[who].is_none() => next.seen[who] = Some(now.money),
            Step::Take(who) if !now.paid[who] => {
                next.money = now.seen[who]? - 5;
                next.paid[who] = true;
            }
            _ => return None,
        }
        Some(next)
    }
    fn promises(&self, all: &mut Promises<Self>) {
        all.always("no payment is lost", |_, now| now.paid != [true; 2] || now.money == 0);
    }
    fn may_end(&self, now: &Now) -> bool {
        now.paid == [true; 2]
    }
}

fn main() {
    println!("{}", check(&Account));
}
```

It says what went wrong, step by step:

```text
broken: 12 states, 12 steps, 4 deep
"no payment is lost": the last state breaks it
  start: Now { money: 10, seen: [None, None], paid: [false, false] }
  1. Look(0): Now { money: 10, seen: [Some(10), None], paid: [false, false] }
  2. Look(1): Now { money: 10, seen: [Some(10), Some(10)], paid: [false, false] }
  3. Take(0): Now { money: 5, seen: [Some(10), Some(10)], paid: [true, false] }
  4. Take(1): Now { money: 5, seen: [Some(10), Some(10)], paid: [true, true] }
```

Build it from the root of this repository, with [the toolchain](../../toolchain/README.md): `guizo/stack/build.sh account.rs account model`.

## What you can promise

- **`always`**: it holds in every state. The way to one where it does not is the shortest there is.
- **`sometimes`**: it holds in some state. This finds the model in which nothing happens.
- **`stays_possible`**: from every state there is a way to one where it holds.
- **`in_the_end`**: whatever happens, there comes a state where it holds.
- **`leads_to`**: whatever happens, after one thing comes another.
- **`settles`**: whatever happens, from some state on it holds for good.

A state after which nothing can happen is reported too, unless `may_end` allows it. The last three promises are about runs that can go on for ever, and what breaks one is shown as a way and the round that it repeats. `weakly_fair` and `strongly_fair` leave out the runs in which a step is put off for ever.

`Search` sets how many states are kept and how far it goes. **A search that met a limit answers `Part`, and never `Holds`.** With `every` it goes on after the first broken promise, and gives the shortest way to each.

`compare` makes a new real thing for each step of the model, has it take that step, and tells the first one after which the two differ. `History` notes the calls that threads make at the same time, and looks for an order in which the same calls, one at a time, give the same answers.

## Where it stops

- What holds is the model. The program can still differ from it: `compare` helps, for code that takes one step at a time.
- The number of states has to be finite and fit in memory. Each state is kept once, whole, so two states are never taken for one.
- The way that breaks one of the last three promises is a real one, and not always the shortest.
- Nothing proves that the search leaves no state out. The tests ask 4,000 small graphs by chance, and a second, slow way of answering agrees on each.

## Where the idea comes from

From `pkg/verify` of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it is here. Blood has more: it can check that states which are called the same are so, draws a model as a diagram, and compares every state of a real thing that can be saved and restored. The search for an order of calls is that of Wing and Gong (1993), with what Lowe added in 2017.
