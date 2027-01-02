# Changelog

## v0.1.0

- `version::parse` — the semver.org grammar: a numeric core with no leading
  zeros, an optional `-prerelease`, an optional `+build`.
- `compare::compare` — the full precedence order: prerelease identifiers
  compare numerically when all-digit and below alphanumeric ones, fewer
  identifiers sort first, build metadata is ignored.
- `range::parse_range` and `range::satisfies` — caret, tilde and exact
  ranges, with the left-most-non-zero caret rule.
- Machine-checked contracts: `bazel build //:semver` discharges every loop
  invariant and `requires` clause the compiler generates.
