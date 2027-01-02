# rattle-cron

[![verify](https://github.com/telotonet/rattle-cron/actions/workflows/verify.yml/badge.svg)](https://github.com/telotonet/rattle-cron/actions/workflows/verify.yml)

Five-field cron expressions for Rattle: a parser that turns `*/15 9-17 * * 1-5` into bitmasks, a
matcher that says whether a schedule fires at a given minute, and a search for the next minute that it
fires on the same day. The parser is proved never to panic on any input, and the matcher is proved to
compute a short, readable specification, including cron's rule for combining the two day fields.

This is an unofficial library. It is not affiliated with or endorsed by Anthropic. Rattle is a research
preview, and this library was checked against upstream commit `3237c14`.

## API

```rattle
pub struct Schedule {
    pub minutes: u64,       // bit i set: minute i (0-59)
    pub hours: u32,         // hours 0-23
    pub days: u32,          // days of the month 1-31
    pub months: u16,        // months 1-12
    pub weekdays: u8,       // days of the week 0-6, where 0 is Sunday
    pub day_star: bool,     // the day-of-month field starts with `*`
    pub weekday_star: bool, // the day-of-week field starts with `*`
}

pub fn parse(text: &[u8]) -> Option<Schedule>
pub fn parse_str(text: &str) -> Option<Schedule>
pub fn matches(s: &Schedule, minute: u8, hour: u8, day: u8, month: u8, weekday: u8) -> bool
pub fn next_in_day(s: &Schedule, day: u8, month: u8, weekday: u8, hour: u8, minute: u8) -> Option<(u8, u8)>
```

The syntax that `parse` accepts: five fields (minute, hour, day of the month, month, day of the week),
separated by spaces or tabs, with spaces allowed around them. A field is a comma-separated list of
terms, and a term is `*`, `a` or `a-b`, optionally followed by `/step`. As in Vixie cron, `a/step` runs
from `a` to the field's largest value, and day of the week 7 means Sunday, like 0. Names such as `MON`
or `JAN`, and macros such as `@daily`, are not accepted. Anything else gives `None`.

The fields are kept as bitmasks, so a `Schedule` can also be built by hand.

## What is proved

Every function is `#[total]`: it never panics, has no undefined behaviour and always returns. For
`parse` this means that no input, however long or malformed (including numbers too large for any
integer type), can make it panic, index out of bounds, overflow or loop.

The specification is in [`specs/Lib.antt`](specs/Lib.antt). In full:

```antt
-- Whether bit `i` of `mask` is set: whether value `i` is in a field.
has mask i = eqb (mask / 2 ^ i % 2) 1

-- Whether a time is a real one: minute 0-59, hour 0-23, day 1-31, month 1-12, weekday 0-6 (Sunday is 0).
valid minute hour day month weekday =
    ltb minute 60 && ltb hour 24 && leb 1 day && leb day 31 && leb 1 month && leb month 12 && ltb weekday 7

-- cron's rule for the two day fields: if either of them starts with `*`, a day has to be in both;
-- otherwise it has to be in at least one of them.
day_rule day_star weekday_star in_days in_weekdays =
    cond (day_star || weekday_star) (in_days && in_weekdays) (in_days || in_weekdays)

-- Whether a schedule fires at a time.
matches s minute hour day month weekday =
    valid minute hour day month weekday
    && has s.minutes minute && has s.hours hour && has s.months month
    && day_rule s.day_star s.weekday_star (has s.days day) (has s.weekdays weekday)

-- The same at minute `t` of a day, counted from midnight.
fires_at s day month weekday t = matches s (t % 60) (t / 60) day month weekday
```

`day_rule` is the rule of Vixie cron and its descendants: `0 0 13 * 5` fires on every 13th and on
every Friday, while `0 0 * * 5` fires only on Fridays.

The contracts:

```rattle
pub fn matches(s: &Schedule, minute: u8, hour: u8, day: u8, month: u8, weekday: u8) -> bool
    ensures { result ≡ specs.matches s.now minute hour day month weekday }

pub fn next_in_day(s: &Schedule, day: u8, month: u8, weekday: u8, hour: u8, minute: u8) -> Option<(u8, u8)>
    ensures found {
        (h m : ℕ) → result ≡ Some (h, m)
        → (h < 24) × (m < 60) × (hour * 60 + minute ≤ h * 60 + m)
          × (specs.matches s.now m h day month weekday ≡ true)
    }
    ensures first {
        (h m t : ℕ) → result ≡ Some (h, m) → hour * 60 + minute ≤ t → t < h * 60 + m
        → specs.fires_at s.now day month weekday t ≡ false
    }
    ensures none {
        result ≡ None → (t : ℕ) → hour * 60 + minute ≤ t → t < 1440
        → specs.fires_at s.now day month weekday t ≡ false
    }
```

So `next_in_day` returns a minute at or after the start that matches, with no match between the start
and it, and returns `None` only if nothing matches until midnight.

Inside the parser, the step that turns a term `a-b/step` into bits is proved too (`set_range` in
`src/lib.rt`):

```rattle
fn set_range(mask: u64, a: u32, b: u32, step: u32) -> u64
    requires { b < 64 }
    requires { 1 ≤ step }
    ensures { (i : ℕ) → specs.has result i ≡ (specs.has mask i || specs.in_steps a b step i) }
```

where `in_steps a b step i = leb a i && leb i b && eqb ((i - a) % step) 0`.

The `#[total]` tests in `src/lib.rt` are proved to pass: they check `matches` on both day rules,
on times out of range, and `next_in_day` on concrete schedules (`0 9 * * 1-5` and `0 * * * *`).

The build uses no axioms, no unproved modules and no foreign code.

## What is not proved

- That `parse` reads the text correctly. Its totality is proved, and so is the bit-setting step above,
  but no contract relates the text to the masks that it returns. The tests `parses_expressions` and
  `rejects_bad_expressions` check this on examples at run time only.
- Anything about calendars: `matches` and `next_in_day` take the day of the week from the caller,
  and do not check that it agrees with the date, or that the day exists in that month.
- `next_in_day` searches one day. Finding the next run across days is left to the caller (call it
  again for the following days, starting at `0:00`).

## Using it

Rattle has no package manager yet, so depend on this repository as a Bazel module. You need a checkout of [anthropics/rattle](https://github.com/anthropics/rattle) at commit `3237c14`.

```starlark
# MODULE.bazel
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_cron")
git_override(module_name = "rattle_cron", remote = "https://github.com/telotonet/rattle-cron.git", branch = "main")
```

```starlark
# BUILD.bazel
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(name = "mine", deps = ["@rattle//library/std", "@rattle_cron//:cron"])
```

To check every proof in this repository on its own:

```sh
bazel build --override_module=rattle=/path/to/rattle/rattle //:cron
```

CI does the same on each push, using a community-built toolchain image (see `.github/workflows/verify.yml`).

## License

Apache-2.0, see [LICENSE](LICENSE).
