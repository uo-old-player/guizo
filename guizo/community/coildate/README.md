# coildate

Dates of the Gregorian calendar, written in [Rattle](https://github.com/anthropics/rattle), with contracts that say exactly what each function returns.

```rust
let date = Date::read(b"2026-12-19")?;
date.weekday();                              // 6, a Saturday
Date::from_number(date.number() + 14)?.write(); // b"2027-01-02"
```

> [!WARNING]
> **Rattle proves every contract here, but Rattle itself is an unaudited research preview with known holes.** Its front end is trusted and not verified, and these specifications have had no independent review.

| Function | Promises |
|---|---|
| `Date::new` | A date for exactly the days that there are, from 0000-01-01 to 9999-12-31. No other code can make a `Date` that isn't one |
| `number` | How many days it is after 0000-01-01, as [`number`](coildate/specs/Calendar.antt) counts them year by year and month by month. It is below 3652425, so a `u32` has room to add days to it |
| `Date::from_number` | The date with this number, and `None` only after the last day |
| `weekday` | 1 for Monday to 7 for Sunday |
| `<`, `cmp` and the other comparisons | The order by the year, then the month, then the day, as [`compare`](coildate/specs/Order.antt) has it. `==` says whether all three are the same |
| `write`, `Date::read` | The extended calendar form of ISO 8601 with a year of four digits, like `2026-12-19`, which RFC 3339 calls `full-date`, and the date that it was written from. `read` takes nothing but what `write` gives, so neither `20261219` nor week dates such as `2026-W51-6` |

Days are counted right, by [four laws](coildate/proofs/CalendarLaws.antt) about the specification: the first day has the number 0, the day after has the next number (`number-next`), no two dates have the same one (`number-unique`), and dates compare as their numbers do (`in-order`). `number` and `from_number` take no loop over the years.

It uses the same rules for days before 1582, as ISO 8601 does. So old dates can differ from what was written at the time. 1970-01-01 has the number 719528.

## To do

- [x] Prove the contracts of all functions ([`Goals`](coildate/proofs/Goals.antt))
- [x] Prove that the specification counts days ([`CalendarLaws`](coildate/proofs/CalendarLaws.antt))
- [x] Give comparisons contracts, and prove that an earlier day is less ([`in-order`](coildate/proofs/CalendarLaws.antt))
- [x] Plant the bugs of [`bugs.py`](tests/bugs.py), and require that the proofs refuse each ([`refused.py`](tests/refused.py))
- [ ] Read and write times with an offset, as RFC 3339 has them
- [ ] Give the week of ISO 8601, and add months and years

Time zones are left out, since their rules change several times a year.

## Checks

`ci/verify.sh` runs the first four. GitHub [runs all five](.github/workflows/ci.yml) where its machine has enough memory for Rattle, and [`prove_locally.sh`](ci/prove_locally.sh) does on your own, and can show the result at the commit. [`logic.py`](tests/logic.py) needs no Rattle: it takes the contracts out, tests what is left as ordinary Rust, and plants bugs that the tests have to find.

1. [`check_policy.py`](ci/check_policy.py) refuses build files that skip proofs, assume axioms or call foreign code, and proofs that nothing checks.
2. `bazel build //...` checks the proofs.
3. `bazel test //...` runs the unit tests.
4. [`differential.py`](tests/differential.py) compares the executable with Python's `datetime`, for the ends of all months of 400 years, the ends of all years, and random dates, numbers and texts. The proofs don't replace this, since Rattle's front end is trusted and not verified.
5. [`refused.py`](tests/refused.py) plants bugs in the source, and fails unless the proofs refuse each. `prove_locally.sh` and GitHub run it after the others, in their own copy, since it changes files.

## Using it

Rattle itself has no package registry. Copy the folder `coildate/` to your own Bazel workspace, and add `//coildate` to the `deps` of your crate. The build then checks the proofs on your side too.

## Building

You need x86-64 Linux with AVX2 and 16 GiB of memory.

```sh
ci/install_toolchain.sh ~/rattle   # gets Rattle, its compiler and Bazel, and writes user.bazelrc
ci/verify.sh
```

Rattle has no releases yet, so the compiler is [our build](https://github.com/iluebbe/coilback/releases/tag/toolchain-3237c14) of the commit in [`toolchain/pin.env`](toolchain/pin.env), which also has its hash. To trust nobody, [bootstrap it](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) yourself, in hours and with 32 GiB of memory, put it in `~/rattle/rattle/build/rattle`, and write its hash there.

## License

[Apache License 2.0](LICENSE), the same as Rattle. [`NOTICE`](NOTICE) says whose work this is. This project isn't by Anthropic.
