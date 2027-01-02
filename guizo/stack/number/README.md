# Exact decimal numbers, and integers of any size

`Decimal` counts money without the errors of `f64`: `0.10` and `0.20` make `0.30`. `BigInt` is an integer that never overflows. Both come from [Open Rattle](https://github.com/openrattleorg/rattle/tree/4f36dbef49b2921158e45ac58736b33c6f5cbd3e/stack/number), and [what was changed](#what-was-changed) is below. Tested, not proved.

```rust
use number::{Decimal, Rounding};

let price = Decimal::parse("19.99")?;
let total = price.mul(&Decimal::parse("3")?)?;
assert_eq!(total.format(), "59.97");
let each = total.div(&Decimal::parse("7")?, 2, Rounding::MidpointNearestEven)?;
assert_eq!(each.format(), "8.57");
```

[examples/bill.rs](examples/bill.rs) is a whole program:

```sh
guizo/stack/build.sh guizo/stack/number/examples/bill.rs bill number
./bill 19.99 5.01 0.10
```

```text
total      25.10
paid       22.59
each        7.53
left        0.00
```

## What it promises

- **Sums, differences and products** are exact. A sum keeps the longer of the two scales, and a product has both together: `2.50` times `0.20` is `0.5000`. `1.2` and `1.20` are equal, and each is written as it came.
- **Division and `round`** take the number of places and one of three rules: towards zero, a tie away from zero, or a tie to the even digit. They round once, from the whole remainder.
- **An integer division** goes towards zero, and what is left has the sign of the first number, as `/` and `%` do in Rust.
- **Zero has no sign.** `-0.00` is read, and written as `0.00`.
- **What cannot be done is an `Error`**, and never a panic: a text that is no number, a zero divisor, more than 10,000 places, or a text of more than 20,000 digits. `BigInt::parse_within` takes a limit of your own.

A text has only digits, one sign and one point with a digit on each side: no exponent, no `1,000`, no spaces. There is no square root and no logarithm. Numbers that you multiply again and again grow without a limit, so keep a count of your own there.

## How it was tested

[tests/cases.py](tests/cases.py) draws numbers from a seed and asks the `decimal` of Python. Its 4,400 answers are in [tests/cases.txt](tests/cases.txt), and a test compares each one, with both compilers. In 414 of them the division has to correct its guess, which is rare in numbers drawn at random. A run of 220,000 cases with another seed, on 2026-12-31, agreed as well.

```sh
python3 guizo/stack/number/tests/cases.py 220000 7 > cases.txt
```

`NUMBER_CASES` names such a file for the tests.

## What was changed

- **A limit on what `parse` reads.** Before, a text of a megabyte was read, and its square took about half an hour, by the time that 20,000 digits took. A stranger who sends a number could hold a server that long.
- **Products and quotients in blocks of nine digits**, where it was one digit at a time. The square of a number of 20,000 digits takes 10 ms, and took 765 ms (MEASURED once, with `rustc -O`).
- **Width, zeros and `+` in a format.** `{:>10}` was accepted and did nothing.
- **Words for the errors**, so that `Error` works with `?` in a function that returns `Box<dyn std::error::Error>`.
