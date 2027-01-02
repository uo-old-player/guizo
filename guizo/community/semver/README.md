# rattle-semver

[![Stars](https://img.shields.io/github/stars/Zdgsd/rattle-semver?style=social)](https://github.com/Zdgsd/rattle-semver) [![Release](https://img.shields.io/github/v/release/Zdgsd/rattle-semver)](https://github.com/Zdgsd/rattle-semver/releases) [![Rattle](https://img.shields.io/badge/rattle-package-blue)](https://github.com/anthropics/rattle)

Semantic versioning, in [Rattle](https://github.com/anthropics/rattle). The npm `semver` library
ported natively: parse, compare, and caret/tilde ranges under machine-checked contracts.

```console
$ rattle-pm add https://github.com/Zdgsd/rattle-semver@v0.1.0
rattle-pm: added rattle-semver -> git+https://github.com/Zdgsd/rattle-semver?tag=v0.1.0
```

```rattle
use semver::range::satisfies;
use semver::version::parse;

let v = match parse("1.2.3-beta.1") {
    Ok(v) => v,
    Err(msg) => panic!(msg),
};
assert!(satisfies("1.5.0", "^1.2.3"));   // true — the caret allows anything below 2.0.0
assert!(satisfies("2.0.0", "^1.2.3"));   // false — a new major is outside
assert!(satisfies("1.3.0", "~1.2.3"));   // false — the tilde allows anything below 1.3.0
```

- `parse(text: &str) -> Result<Version, String>` — the semver.org grammar: a numeric core with no
  leading zeros, an optional `-prerelease` of dot-separated alphanumeric-or-hyphen identifiers, an
  optional `+build` metadata.
- `compare(a: &Version, b: &Version) -> Ordering` — the full precedence order: major, then minor,
  then patch; a prerelease sorts below its release; numeric identifiers compare numerically and
  sort below alphanumeric ones; fewer identifiers sort first; build metadata is ignored.
- `parse_range(text: &str) -> Result<Range, String>` and `satisfies(version: &str, range: &str)
  -> bool` — caret, tilde and exact ranges. The caret rule is npm's left-most-non-zero rule:
  `^1.2.3` allows `>=1.2.3 <2.0.0`, `^0.2.3` allows `>=0.2.3 <0.3.0`, `^0.0.3` allows
  `>=0.0.3 <0.0.4`.

## Status: rung 2 of the ladder — proved

`proved = true`. The receipt: `bazel build //:semver` exits 0 on a clean tree (417 seconds), and
`bazel test //:semver_test` runs all 18 tests green. The proof pass discharged every loop
invariant and `requires` clause the compiler generates; five obligations needed explicit answers
in `proofs/Lib.antt` and are written there with their reasoning:

- `compare-all_digits-loop-i-init` / `compare-all_digits-loop-i-preserved` — the prerelease
  comparison loop's `i` stays in bounds and monotone across iterations.
- `compare-all_digits-in_bounds-xs` / `compare-all_digits-overflow_add-i` — the numeric-identifier
  comparison's digit reads and `value * 10 + d` accumulation stay inside 64 bits.
- `version-impl-Scanner-a-number-in_bounds-self-bytes` — the leading-zero check reads
  `bytes[start]`; the loop invariant carries `pos-monotone` alongside `pos-in-bounds`, which is
  what turns "the loop moved pos" into "start is inside the input".

The digit parser follows the same shape as std's proved `parse_digits`: the scan and the
accumulation are ONE loop, so the digit value is computed while the byte is still in scope and
bounded — a second loop re-reading the bytes would lose that bound and the overflow guard with it.

## v0 scope

One comparator per range: `Range::Exact`, `Range::Caret`, `Range::Tilde`. Not yet here, and named
as the next rung: partial versions (`1.2.x`, `1.x`), the wildcard `*`, comparator sets joined by
`||` and comma (`>=1.2.3 <2.0.0 || ~3.0.0`), and hyphen ranges (`1.2.3 - 2.3.4`).

## Build

```sh
bazel build //:semver                      # proves the contracts; exits 0
bazel test //:semver_test                  # runs the 18 tests
bazel run //:semver.tests.dev              # the dev trial
```

Consuming from another Bazel module needs the usual override, as in the rattle repo's own
`tests/outside`:

```python
bazel_dep(name = "rattle-semver")
local_path_override(module_name = "rattle-semver", path = "…")
```