#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Writes the record of a run of the workflow `windows` or `arm64` from what the run left. `passed` has the names of the
# programs that did there what their tests ask for, and `known` those that end in another way on that system, for a reason
# that is written down in rattle/tests. A run that did not succeed gets no record.
#
# Usage: system-record.sh KIND RUN
# KIND is the name of the workflow. It needs `gh`, signed in, and `jq`.
set -euo pipefail

usage="usage: system-record.sh KIND RUN"
kind=${1:?$usage}
run=${2:?$usage}
case $kind in
  windows) what="Test programs that this tree built for Windows on Linux, run on Windows: the small ones of rattle/tests/windows, those of the crate \`windows\`, those of the standard library, and those of rattle/tests/programs and rattle/tests/library. Nothing about them is proved." ;;
  arm64) what="Test programs that this tree built for Linux on ARM64 on x86-64, run on ARM64: those of rattle/tests/dialect, rattle/tests/programs and rattle/tests/library. Nothing about them is proved." ;;
  *) echo "$usage, and there is no kind called $kind" >&2 && exit 2 ;;
esac
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

gh run view "$run" --json conclusion,createdAt,databaseId,event,headBranch,headSha,url,workflowName > "$work/run.json"
[ "$(jq -r '.workflowName + " " + .conclusion' "$work/run.json" | tr -d '\r')" = "$kind success" ] || {
  echo "system-record: $run is not a run of the workflow $kind that succeeded" >&2
  exit 1
}
gh run download "$run" --name "$kind" --dir "$work/out"
[ ! -s "$work/out/failed.txt" ] || { echo "system-record: a program of the run failed" >&2 && exit 1; }

record=guizo/measurements/$kind-run-$run.json
jq -n --slurpfile run "$work/run.json" --arg what "$what" --rawfile facts "$work/out/facts.tsv" --rawfile times "$work/out/times.tsv" \
  --rawfile passed "$work/out/passed.txt" --rawfile known "$work/out/known.txt" --rawfile programs "$work/out/SHA256SUMS" '
  def lines: split("\n") | map(rtrimstr("\r") | select(. != ""));
  def table: lines | map(split("\t") | {(.[0]): .[1]}) | add;
  ($facts | table) as $facts
  | if $facts.commit != $run[0].headSha then error("the programs are of \($facts.commit), and the run of \($run[0].headSha)") else . end
  | if ($passed | lines) == [] then error("nothing passed") else . end
  | {
      schema: 1,
      what: $what,
      label: "MEASURED",
      run: $run[0],
      compiler: {published: $facts.published, sha256: $facts.compiler_sha256, sources: $facts.rattle_tree},
      seconds: ($times | table | map_values(tonumber)),
      programs: ($programs | lines | length),
      passed: ($passed | lines),
      known: ($known | lines)
    }' | tr -d '\r' > "$work/record.json"
mv "$work/record.json" "$record"
echo "$record: $(jq '.passed | length' "$record" | tr -d '\r') passed, $(jq '.known | length' "$record" | tr -d '\r') known to differ"
