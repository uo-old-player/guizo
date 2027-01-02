#!/usr/bin/env bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Writes the record of a run of the workflow `crates`. `passed` has the name of each project of guizo/crates/tests that
# did the same with Cargo and with Guizo. A run that did not succeed gets no record, and neither does one that compared
# other projects than its commit has.
#
# Usage: crates-record.sh RUN
# It needs `gh`, signed in, and `jq`, and the commit of the run in this checkout.
set -euo pipefail

run=${1:?usage: crates-record.sh RUN}
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

gh run view "$run" --json conclusion,createdAt,databaseId,event,headBranch,headSha,url,workflowName > "$work/run.json"
[ "$(jq -r '.workflowName + " " + .conclusion' "$work/run.json" | tr -d '\r')" = "crates success" ] || {
  echo "crates-record: $run is not a run of the workflow crates that succeeded" >&2
  exit 1
}
gh run download "$run" --name crates --dir "$work/out"
commit=$(jq -r .headSha "$work/run.json" | tr -d '\r')
released=guizo/measurements/$(git show "$commit:guizo/toolchain/released.toml" | sed -n 's/^record = "\(.*\)"$/\1/p')
git show "$commit:$released" > "$work/released.json"
tr -d '\r' < "$work/out/compared.txt" | sed -n 's/^\([a-z0-9_-]*\): the same [0-9]* bytes, .*/\1/p' | sort > "$work/passed.txt"
git ls-tree -r --name-only "$commit" guizo/crates/tests | sed -n 's|^guizo/crates/tests/\([^/]*\)/Cargo\.toml$|\1|p' | sort > "$work/there.txt"
diff "$work/there.txt" "$work/passed.txt" >&2 || {
  echo "crates-record: $run did not compare the projects of its commit" >&2
  exit 1
}

record=guizo/measurements/crates-run-$run.json
jq -n --slurpfile run "$work/run.json" --slurpfile released "$work/released.json" --arg record "$released" \
  --rawfile passed "$work/passed.txt" '{
    schema: 1,
    what: "The projects of guizo/crates/tests, each built with Cargo and with the compiler that was published at that commit. The two programs printed the same bytes and ended with the same status. None of it is a proof",
    label: "MEASURED",
    run: $run[0],
    command: "guizo/crates/tests/compare.py",
    compiler: {
      record: $record,
      version: $released[0].build_info.version,
      sha256: $released[0].build_info.compiler_sha256
    },
    passed: ($passed | split("\n") | map(select(. != "")))
  }' | tr -d '\r' > "$record"
echo "$record: $(jq '.passed | length' "$record" | tr -d '\r') projects"
