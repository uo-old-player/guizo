# cocircle

Six exact plane geometry tests for CAD drawings, maps and meshes on a
whole-number grid. Each coordinate can be any signed 64-bit integer.
`parse_fixed` reads decimal coordinates on that grid without rounding.
Use the same number of decimal places for every point on both axes.
A different scale can turn a circle into an ellipse.

To use it in your own Rattle project, copy the [complete example](docs/first-use.md) and build it. Before you move to a newer version, read [what can change](docs/guarantees.md#using-another-release).

[![proved build](https://github.com/BackendCat/cocircle/actions/workflows/proved.yml/badge.svg)](https://github.com/BackendCat/cocircle/actions/workflows/proved.yml)
[![Rattle at commit 3237c14](https://img.shields.io/badge/Rattle-3237c14-5cc8b8)](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
[![platform: x86-64 Linux](https://img.shields.io/badge/platform-x86--64%20Linux-e9a93c)](#limits)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue)](#license)

Rattle is a Rust-like research preview with checked proofs.
Trials took 3 min 39 s to 14 min. One used 17 GiB including caches
and compiler. See [Install](#install). For floating coordinates or hulls, see
[other libraries](#other-libraries).

## Example

Which side of the circle through three corners is a point on? Floating
numbers round large coordinates, so a point on the circle can come out
inside. These answers are exact.

`circle_side` checks the turn first. Three points on a line can give a positive
`in_circle` sign even though they do not determine a circle.

```rust
#![targets("x86_64-linux")]

use cocircle::{circle_side, CircleSide, Point};

fn position(a: Point, b: Point, c: Point, p: Point) -> &'static str {
    match circle_side(a, b, c, p) {
        CircleSide::NoCircle => "no unique circle",
        CircleSide::Inside => "inside",
        CircleSide::On => "on",
        CircleSide::Outside => "outside",
    }
}

#[unconfined]
fn main() {
    let a = Point { x: 0, y: 0 };
    let b = Point { x: 4, y: 0 };
    let c = Point { x: 0, y: 4 };
    let p = Point { x: 2, y: 2 };
    println!("{}", position(a, c, b, p));
    println!("{}", position(a, b, c, Point { x: 4, y: 4 }));
    println!("{}", position(a, b, Point { x: 2, y: 0 }, p));
}
```

The [program](examples/circle) tries clockwise corners, a square and three points on a line.

```text
inside
on
no unique circle
```

## Install

On x86-64-v3 Linux, install [Bazelisk](https://bazel.build/install/bazelisk)
as `bazel`, Bash, GCC, Git, Python 3, curl, sha256sum, GNU tar and zstd. `tools/setup.sh`
fetches the [unofficial Rattle build](https://github.com/BackendCat/rattle-prebuilt/releases/download/rattle-3237c1496/rattle-3237c1496-linux-x86_64.tar.zst)
and checks its SHA-256. The last line proves and runs the example.

```sh
git clone https://github.com/BackendCat/cocircle.git &&
  cd ./cocircle &&
  tools/setup.sh &&
  bazel run //examples/circle
```

The first build also proves Rattle's standard library. On 8 cores that
took 11 to 14 minutes, 9 GiB of memory and 10 GB of disk. Another test took
5 minutes, and 17 GiB with the compiler and all caches. `tools/check-all.sh`
runs [all checks](docs/verification.md#checks), with a few dozen planted bugs.

In your own project, `MODULE.bazel` names both dependencies:

```starlark
bazel_dep(name = "cocircle")
git_override(
    module_name = "cocircle",
    remote = "https://github.com/BackendCat/cocircle.git",
    tag = "v0.2.1",
)

bazel_dep(name = "rattle")
local_path_override(
    module_name = "rattle",
    # The rattle/ folder of Rattle at 3237c1496bb7566637d2bacf51c67d8c984d4e56
    path = "../cocircle/.cache/upstream/rattle",
)
```

Add `"@cocircle//:cocircle"` to the `deps` of your target. For a new
project, [paste this block](docs/api.md#start-a-project), which writes all six files.
[Building Rattle from source](docs/verification.md#tools) also works.

## Library

`Point { x: i64, y: i64 }`, `Sign::{Negative, Zero, Positive}` and `CircleSide::{Inside, On, Outside, NoCircle}` are the public types.

| Call | Answer |
|---|---|
| `orientation(a,b,c)` | Positive for a left turn with y up, Negative for right, Zero on a line |
| `parse_fixed(text, places)` | Read ASCII bytes at exactly this many decimal places. Returns `None` for a bad spelling or an out-of-range result |
| `circle_side(a,b,c,p)` | Inside, On or Outside for clockwise or anticlockwise corners. NoCircle for collinear or repeated corners |
| `in_circle(a,b,c,p)` | Compare with `orientation(a,b,c)`. For a nonzero turn, matching signs mean inside, Zero on, opposite signs outside |
| `on_segment(p,a,b)` | On AB, including the ends |
| `segments_meet(a,b,c,d)` | AB and CD touch, overlap or cross, even between grid points |
| `in_triangle(p,a,b,c)` | Inside or on the boundary, including a segment or point if flat |

## Other libraries

- [rattle-ds](https://github.com/omnet-systems/rattle-ds) has exact `i32` turns and segments, convex hulls and polygon queries.
- [Rust robust](https://docs.rs/robust/1.2.0/robust/) has adaptive predicates for floating coordinates.
- [meshR](https://github.com/shubhs650/meshR) meshes STEP models and has 3D predicates.

## Guarantees

Every call terminates without panic, heap allocation or I/O. Both signs
match integer determinants without overflow or rounding. Each Boolean
answers the geometric question in both directions.
[All guarantees and their proofs](docs/guarantees.md).

## Speed

Median nanoseconds per call on a shared AMD EPYC 9575F. All three
libraries take the same signed `i32` coordinates here. cocircle checks
the range at run time and accepts the full `i64` grid.

| Query | cocircle | rattle-ds | Rust robust |
|---|---:|---:|---:|
| Random turn | 3.90 | 2.27 | 8.26 |
| Random circle | 9.49 | - | 12.02 |
| Circle through square corners, exact tie | 9.70 | - | 580.73 |
| Random point on segment query | 3.61 | 2.27 | - |
| Random segment meeting | 19.30 | 14.96 | - |
| Random point in triangle query | 15.38 | - | - |

Run `tools/compare.sh` with Rust installed. [Inputs, method and full grid](docs/verification.md#speed).

## Limits

- Rounding decimals onto the grid can move a point across an edge, so use
  one common scale with `parse_fixed`. [How to scale](docs/api.md#bring-decimals-onto-the-grid).
- The query point is the first argument to `on_segment` and `in_triangle`,
  the last to `circle_side` and `in_circle`. The compiler accepts either order.
- Screen coordinates with y down reverse left and right.
- No intersection coordinates, tolerance, triangulation or tie rule.
  If all four corners lie on one circle, keep the current diagonal to avoid flipping back and forth.
- Only x86-64 Linux. The compiler and proof checker are trusted.

## Documentation

[API and a mesh example](docs/api.md) | [Verification](docs/verification.md) |
[Changelog](CHANGELOG.md) | [Contributing](CONTRIBUTING.md) | [Security](SECURITY.md)

## License

[MIT](LICENSE), with [Apache-2.0 proof code from meshR](third_party/README.md).

AI agents (Claude and Codex) wrote the code, the proofs and the texts. [docs/guarantees.md](docs/guarantees.md) says what is proved, what is tested and what is trusted.
