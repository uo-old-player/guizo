#!/bin/bash
# Keep the optional dependencies out of the library's Bazel module.
set -euo pipefail
unset CDPATH
cd "$(dirname "$0")/.."
repo=$PWD
mkdir -p .scratch/speed/{ds,src}
cd .scratch/speed

ds=f5f0422cb915a46e91675037a998d97e7ae4d863
curl -fsSL --retry 2 "https://codeload.github.com/omnet-systems/rattle-ds/tar.gz/$ds" -o ds.tar.gz
echo "1528ff272512d18d9533fa192b7c26aebf3910797bb450f7696b394d5ffd1219  ds.tar.gz" | sha256sum -c
curl -fsSL --retry 2 https://static.crates.io/crates/robust/robust-1.2.0.crate -o robust.tar.gz
echo "4e27ee8bb91ca0adcf0ecb116293afa12d393f9c2b9b9cd54d33e8078fe19839  robust.tar.gz" | sha256sum -c
tar -xzf robust.tar.gz
tar -xzf ds.tar.gz -C ds --strip-components=1
python3 ds/scripts/parts copy neighbor orientation
python3 neighbor/scripts/index

cp "$repo"/{.bazelrc,.bazelversion} .
printf "ds\nrobust-1.2.0\n" > .bazelignore
cp "$repo"/tests/speed/{main,timing}.rs src/
cat > MODULE.bazel <<MODULE
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "$repo/.cache/upstream/rattle")
bazel_dep(name = "cocircle")
local_path_override(module_name = "cocircle", path = "$repo")
MODULE
cat > neighbor/BUILD.bazel <<'BUILD'
load("@rattle//bazel:rules.bzl", "rattle_library")

rattle_library(
    name = "rattle_ds",
    visibility = ["//visibility:public"],
    deps = ["@rattle//library/std"],
)
BUILD
cat > BUILD.bazel <<'BUILD'
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "speed",
    o3 = True,
    whole_program = True,
    deps = ["//neighbor:rattle_ds", "@cocircle//:cocircle", "@rattle//library/std"],
)
BUILD
bazel build //:speed
rustc -V
rustc --edition 2021 -O --crate-type lib --crate-name robust robust-1.2.0/src/lib.rs
rustc --edition 2021 -O -C lto --extern robust=librobust.rlib "$repo/tests/speed/compare.rs"
python3 "$repo/tests/speed/run.py"
