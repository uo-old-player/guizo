# How much a piece of code allocates

`allocations` counts what a piece of code allocates, and says when it is more than was agreed. A change that makes a hot function allocate again is then found by a test, and does not wait for somebody to notice that the program got slower.

```rust
use allocations::{Counting, try_at_most};

#[global_allocator]
static COUNTING: Counting = Counting;

/// The longest word of a text. It makes a list of the words first, and has no need to.
fn longest(text: &str) -> &str {
    let mut words = Vec::with_capacity(4);
    words.extend(text.split(' '));
    words.into_iter().max_by_key(|word| word.len()).unwrap_or("")
}

/// The same without the list.
fn longest_without_list(text: &str) -> &str {
    text.split(' ').max_by_key(|word| word.len()).unwrap_or("")
}

fn main() {
    let text = "no word of this is longer than the lengthiest";
    for (name, find) in [("longest", longest as fn(&str) -> &str), ("longest_without_list", longest_without_list)] {
        match try_at_most(0, || find(text)) {
            Ok(word) => println!("{name}: {word}, and it allocates nothing"),
            Err(too_many) => println!("{name}: {too_many}"),
        }
    }
}
```

```text
longest: 3 allocations, of 448 bytes in all, where 0 were agreed. The first too many asked for 64 bytes
longest_without_list: lengthiest, and it allocates nothing
```

It is [an example of this folder](../examples/longest_word.rs). Build it from the root of this repository, with [the toolchain](../../toolchain/README.md): `guizo/stack/build.sh guizo/stack/examples/longest_word.rs longest_word allocations`. A test builds it with Guizo and with `rustc`, and both say these two lines.

## What is here

- **`at_most`** runs a piece of code, and ends the program with that message if it allocates more often than agreed. **`try_at_most`** gives the message back.
- **`count`** gives the numbers: how often the code asked for memory, how many bytes in all, the most that it held at one time, and what it did not free. A `Vec` that grows asks again.

Each thread has its own numbers, so pieces that run side by side don't disturb each other. A part can be counted inside of a whole that is counted too. If the program did not name `Counting` as its allocator, the functions say so and stop, since every count would be zero.

## Where it stops

- **In a `#[test]` it works with `rustc`, and not with Guizo.** The program that runs the tests of a crate with Guizo has the default allocator, whatever the crate names. There a small program like the one above has to ask, and end with an error.
- What other threads allocate for the code is not counted, nor is what C allocates by itself.
- A compiler can leave an allocation out, so an optimised build can have lower numbers.
- It counts while the program runs, on the input that you gave. It proves nothing about another input.

## Where the idea comes from

From `@budget(max_heap_allocs: ..)` of [Blood](https://github.com/anomalyco/blood), at commit `63a0c19c18d48c8789183b847d10446208451af2`, under MIT. No code of it is here. There the budget stands on a test or a function, and it can limit the steps of what runs while compiling. That is not here.
