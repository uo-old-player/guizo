# Staged values

Some values may be used once: a number for one message, a place in a queue, a permit. This page shows how to write that as a library, with no change to the compiler. xWuWux proposed it.

Each step of the work gives a value of a new type, and the next step takes that value by `self`. The type is [linear](../../rattle/docs/GUIDE.md#types-are-linear-unless-they-implement-drop): it is neither `Copy` nor `Drop`, so it has to be used exactly once.

## The example

The library [`tickets`](../programs/tickets/src/lib.rt) hands out numbers. It has no secret and no cryptography in it.

```rattle
#[derive(Drop)]
pub struct Key {
    next: u64,
}

pub struct Ticket {
    number: u64,
}

impl Key {
    pub fn next(&mut self) -> Option<Ticket>
        ensures took { (ticket : ℕ) → result ≡ Some ticket → specs.Took self.old ticket self.new }
        ensures used_up { result ≡ None → (self.old ≡ 2 ^ 64 - 1) × (self.new ≡ self.old) }
    { .. }
}

impl Ticket {
    pub fn spend(self) -> u64
        ensures { result ≡ self }
    { .. }
}
```

The key owns the counter. `next` takes no number, so the caller can't choose one. When the numbers are used up it gives `None`, and never starts again at 0.

## What the types give

The compiler refuses both of these before it looks at any proof.

A ticket that is used twice:

```rattle
let ticket = key.next()?;
let first = ticket.spend();
let second = ticket.spend();
```

```
error: this value may have been moved
```

A ticket that is taken and not used:

```rattle
let _lost = key.next()?;
let first = key.next()?.spend();
```

```
error: a value that can't be dropped is lost here; pass it on, or give its type `Drop` by a derive or a bound
```

Builds after v0.1.0-alpha.7 also print a code after `error`: `[moved-value]` and `[lost-value]`. Both programs are kept as [mistakes](../programs/tickets/mistakes) of the library.

The fields are private, so another crate can't make a ticket or set the counter back. `Key` is not `Copy` and has no `Clone`. No proof here checks that, and a copy of a key would hand out the same numbers again.

## What the contract gives

The types say nothing about the number. A `next` that always gives 7 has the same types. The contract rules that out, with [one definition](../programs/tickets/specs/Lib.antt):

```antt
Took before number after = (number ≡ before) × (after ≡ before + 1)
```

The ticket has the number that the counter stood at, and the counter went up by one. These are natural numbers, which have no largest one, so a counter that went back to 0 would not fit.

The theorem is `no-number-twice` in [Once.antt](../programs/tickets/lemmas/Once.antt). Take any number of tickets from a key, one after another. If places `i` and `j` in the list of their numbers hold the same number, then `i` and `j` are the same place.

"The same key" means that each call starts where the last one left the counter. Two keys made by `Key::new` both start at 0, and their numbers do repeat.

## A linear stage is not enough

Here the second stage is linear too, but the caller chooses the number:

```rattle
let first = key.for_nonce(7);
let second = key.for_nonce(7);
first.finish();
second.finish();
```

This compiles. Each stage is used exactly once, and the number 7 is used twice. Linearity counts the uses of a value, and here there are two values. The [tests of the library](../programs/tickets/src/tests.rt) have this program, and it runs.

What solves it is the owner of the counter: the key keeps the number, and `next(&mut self)` takes no number from the caller. When a number has to come from outside, the type can't help. Then the contract has to ask the caller for a proof that it is new.

## What neither gives

- **Constant time.** No type and no contract here says how long a call takes, or that the time doesn't depend on a secret.
- **What stays in memory.** To use a value up is not to erase it. Its bytes can stay on the stack, in a register or on the heap.
- **That every ticket is spent.** Safe code can still put a value away for good, for example in a static or in a cycle of `Rc`.
- **What happens outside the program.** A key that is made again after a restart starts at 0 again, and so does one in a second process. A program that needs more has to store the counter before it uses the number.

## What was checked

On 2026-12-30, with the published compiler v0.1.0-alpha.7 (MEASURED, by hand and not yet in continuous integration):

- `guizo prove` accepted the library, with its contracts and `no-number-twice`. That command takes a program, so a `main` that does nothing was added to a copy.
- The two programs above were refused with those words. So was a counter that stands still, because the contract of `next` no longer holds, and so was a `two_numbers` that always gives `None`.
- The six tests passed. One of them runs the example that repeats the number 7. The tests were not proved.

The theorem is about calls in a row, each with the contract of `next`. The library has one function that makes such calls, `two_numbers`, and its contract says that it takes both tickets or none: with two numbers left it gives the next two, which differ, and otherwise it gives `None` and the key stays as it was. No proof here covers a program of yours: give it a contract of its own, and use the theorem in its proof.
