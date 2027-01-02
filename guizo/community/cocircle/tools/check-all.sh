#!/bin/bash
# Runs every check of the repository, in order. The exit status is 0 if all of them passed.
# Usage: tools/check-all.sh [STEP..]     steps: docs rules proved differential refused (default: all)
#
# Environment, all optional:
#   BAZEL             the command that runs Bazel (default: bazel)
#   RATTLE_WORKSPACE  another Bazel workspace that depends on this repository as `cocircle`; builds then run there, to
#                     share its proofs of the library. Without it they run here.
# Each step's output is kept in .scratch/check-all/STEP.log.
set -uo pipefail
unset CDPATH

cd "$(dirname "$0")/.." || exit 1
repo=$PWD
logs=$repo/.scratch/check-all
mkdir -p "$logs" || exit 1
export BAZEL=${BAZEL:-bazel}

override=()
if [ "${RATTLE_WORKSPACE:-}" ]; then
  override=("--override_module=cocircle=$repo")
  home=$RATTLE_WORKSPACE; label=@cocircle; out=external/cocircle+
else
  home=$repo; label=; out=.
fi

# The loop below calls step_NAME for each requested step.
step_docs() {
  python3 tools/check-readme.py && python3 -B -m unittest discover -s tests -p "*.py"
}

step_rules() {
  local file
  git ls-files -z -- '*BUILD.bazel' >"$logs/build-files" || return 1
  while IFS= read -r -d '' file; do
    if grep -zlE 'unproved|axioms|proved[[:space:]]*=[[:space:]]*False' -- "$file"; then
      return 1
    elif [ "$?" -ne 1 ]; then
      return 1
    fi
  done <"$logs/build-files"
}

step_proved() {
  cd "$home" || return 1
  "$BAZEL" build "${override[@]}" "$label"//:cocircle "$label"//tests/app "$label"//examples/... || return 1
  "$BAZEL" test "${override[@]}" "$label"//:cocircle_test --test_output=all || return 1
  local bin name
  bin=$("$BAZEL" info bazel-bin)/$out || return 1
  "$bin/tests/app/app" || { echo "the test program exited with $?"; return 1; }
  for name in circle hello; do
    "$bin/examples/$name/$name" | cmp - "$repo/examples/$name/expected.txt" || return 1
  done
}

step_differential() {
  cd "$home" || return 1
  "$BAZEL" build "${override[@]}" "$label"//tests/differential:answers || return 1
  local bin
  bin=$("$BAZEL" info bazel-bin)/$out || return 1
  python3 "$repo/tests/differential/run.py" "$bin/tests/differential/answers"
}

step_refused() { tests/refused/run.sh; }

failed=0
[ $# -gt 0 ] || set -- docs rules proved differential refused
for name in "$@"; do
  if ( "step_$name" ) >"$logs/$name.log" 2>&1; then
    echo "ok      $name"
  else
    echo "FAILED  $name, last lines of $logs/$name.log:"
    tail -n 8 "$logs/$name.log" | sed 's/^/    /'
    failed=1
  fi
done
exit $failed
