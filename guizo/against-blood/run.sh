#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0
#
# Repeats every measurement: Guizo, Blood and Rust, the same programs on the same machine.
#
# usage: run.sh TOOLS WORK [ROUNDS]
#
# TOOLS is a folder with the three compilers, each unpacked as it was published:
#   blood/  blood-0.0.28-linux-x86_64.tar.gz of https://github.com/anomalyco/blood/releases/tag/v0.0.28, with SHA-256
#           6722f48ec0407017595c0539682077132385607710f1657e3766884a6483365b
#   guizo/  the toolchain, as `curl -fsSL https://guizo-lang.org/install.sh | sh` leaves it in ~/.guizo
#   rust/   a toolchain of rustup, such as ~/.rustup/toolchains/stable-x86_64-unknown-linux-gnu
# WORK is a new folder for what is built. The results go to WORK/results.json. ROUNDS is 10 if not given.
#
# Docker builds the image with the network. The programs then run in a container that has no network, no
# capabilities, 4 processors and 6 GB, and that sees only these sources, TOOLS and WORK.
set -euo pipefail

if [ "${1:-}" != inside ]; then
  [ $# -ge 2 ] || { sed -n '5,20s/^# \{0,1\}//p' "$0"; exit 2; }
  here=$(cd "$(dirname "$0")" && pwd) tools=$(cd "$1" && pwd) work=$(mkdir -p "$2" && cd "$2" && pwd) rounds=${3:-10}
  empty=$(mktemp -d)
  docker build -q -t blood-bench:local -f "$here/Dockerfile" "$empty" > /dev/null
  rmdir "$empty"
  exec docker run --rm --init --network none --memory 6g --cpus 4 --cap-drop ALL --security-opt no-new-privileges --user "$(id -u):$(id -g)" \
    -v "$here:/bench/src:ro" -v "$tools:/bench/tools:ro" -v "$work:/bench/work" blood-bench:local bash /bench/src/run.sh inside "$rounds"
fi

rounds=${2:-10} src=/bench/src work=/bench/work tools=/bench/tools
export GUIZO_HOME=$tools/guizo HOME=$work/home BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 PYTHONDONTWRITEBYTECODE=1
export PATH=$tools/blood:$tools/guizo/bin:$tools/rust/bin:$PATH
mkdir -p "$HOME" "$work"/{speed,compile,safety}
ulimit -c 0
echo "start $(date -u +%FT%TZ), load $(cut -d' ' -f1-3 /proc/loadavg)"
[ -f "$work/speed/tree.json" ] || python3 $src/speed/make_inputs.py "$work/speed"
rm -f "$work"/{safety/safety,speed/speed,compile/compile}.json
load() { cut -d' ' -f1-3 /proc/loadavg; }
l0=$(load) t0=$(date -u +%FT%TZ)
python3 $src/speed/measure.py $src "$work/speed" "$work/speed/speed.json" "$rounds"
l1=$(load) t1=$(date -u +%FT%TZ)
python3 $src/compile/measure.py $src "$work/compile" "$work/compile/compile.json" "$rounds" "${GUIZO_CHECK_ROUNDS:-$rounds}"
l2=$(load) t2=$(date -u +%FT%TZ)
python3 $src/safety/judge.py $src/safety "$work/safety" "$work/safety/safety.json"
l3=$(load) t3=$(date -u +%FT%TZ)
python3 - "$work" "$l0" "$l1" "$l2" "$l3" "$t0" "$t1" "$t2" "$t3" <<'E'
import json, os, pathlib, platform, subprocess, sys
work = pathlib.Path(sys.argv[1])
say = lambda *a: subprocess.run(a, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True).stdout.strip()
cpu = next(l.split(":", 1)[1].strip() for l in open("/proc/cpuinfo") if l.startswith("model name"))
memory = int(next(l.split()[1] for l in open("/proc/meminfo") if l.startswith("MemTotal"))) // 1024
result = {
    "machine": {"processor": cpu, "memory_mb": memory, "kernel": platform.release(), "container": "Ubuntu 24.04, 4 processors, 6 GB, no network",
                "load_before_speed_compile_safety_and_after": sys.argv[2:6], "times_utc": sys.argv[6:10]},
    "versions": {"rust": say("rustc", "-V"), "blood": say("blood", "--version"), "clang": say("clang", "--version").splitlines()[0],
                 "guizo": [l for l in say("guizo", "version").splitlines() if l.startswith(("version", "commit"))]},
    "speed": json.loads((work / "speed/speed.json").read_text()),
    "compile": json.loads((work / "compile/compile.json").read_text()),
    "safety": json.loads((work / "safety/safety.json").read_text()),
}
(work / "results.json").write_text(json.dumps(result, indent=1, ensure_ascii=False))
E
echo "end $(date -u +%FT%TZ), load $(load)"
