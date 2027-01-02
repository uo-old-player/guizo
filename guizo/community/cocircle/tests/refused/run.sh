#!/bin/bash
# Each patch beside this file changes the code in one way. The proved build must refuse it, and at the place that
# `expected.txt` names: a build that fails elsewhere shows that the promise is not what stopped it.
#
# Usage: tests/refused/run.sh [NAME..]
#
# RATTLE_WORKSPACE names another Bazel workspace that depends on this one as `cocircle`, to share its proofs of the
# library. Without it the patched copy, `.scratch/refused`, is a workspace of its own and proves the library again, which
# takes about 7 GB more. BAZEL is the command to call.
set -uo pipefail
unset CDPATH

repo=$(realpath "$(dirname "$0")/../..")
copy=$repo/.scratch/refused

# Keep the same Bazel workspace between runs. Only the files in src change.
cd "$repo" || exit 1
entries=$(grep -vE '^(#|$)' tests/refused/expected.txt) || exit 1
patches=$(awk '!/^[a-z][a-z0-9_]* [|] [^[:space:]]/ {exit 1} {print $1}' <<<"$entries") || {
  echo "Invalid row in tests/refused/expected.txt" >&2
  exit 1
}
# Status 1 means a valid expression that does not accept an empty diagnostic.
while IFS="|" read -r name place; do
  if grep -qE -- "${place# }" <<< "" || [ "$?" -ne 1 ]; then
    echo "Invalid or empty diagnostic for ${name% }" >&2
    exit 1
  fi
done <<<"$entries"
diff -u <(printf '%s\n' "$patches" | sort) <(printf '%s\n' tests/refused/*.patch | sed 's|.*/||;s/\.patch$//' | sort) || exit 1
for name in "$@"; do
  if [[ ! $name =~ ^[a-z][a-z0-9_]*$ ]] || ! grep -Fxq -- "$name" <<<"$patches"; then
    echo "Unknown patch: $name"
    exit 1
  fi
done

mkdir -p "$copy/.cache" || exit 1
# A second copy operation would overwrite the first run's pending patch.
exec 9<"$copy" || exit 1
flock -n 9 || { echo "Cannot lock $copy. Is another check already running?" >&2; exit 1; }
if [ -e .cache/upstream ]; then
  ln -sfnT "$repo/.cache/upstream" "$copy/.cache/upstream" || exit 1
fi
git ls-files -z BUILD.bazel MODULE.bazel .bazelversion .bazelrc .bazelignore lemmas specs proofs src |
  xargs -0 cp --parents -t "$copy" || exit 1

# Inside the copy Git would otherwise find the surrounding repository and skip the patch.
apply_patch() (
  cd "$copy" || exit 1
  GIT_CEILING_DIRECTORIES="$repo/.scratch" git apply "$@"
)

proved_build() {
  if [ "${RATTLE_WORKSPACE:-}" ]; then
    cd "$RATTLE_WORKSPACE" && "${BAZEL:-bazel}" build --override_module=cocircle="$copy" @cocircle//:cocircle
  else
    cd "$copy" && "${BAZEL:-bazel}" build //:cocircle
  fi
}

check() { # check NAME PLACE
  local log=$repo/.scratch/refused-$1.log
  local patch=$repo/tests/refused/$1.patch status=0
  apply_patch "$patch" || { echo "FAIL $1: the patch does not apply"; return 1; }
  { (proved_build) 9>&- || status=$?; } >"$log" 2>&1 || status=log_error
  apply_patch -R "$patch" || exit 1
  if [ "$status" = log_error ]; then
    echo "FAIL $1: cannot write $log"
    return 1
  fi
  if [ "$status" -ne 1 ]; then
    echo "FAIL $1: expected a failed build (exit 1), got $status"
    return 1
  fi
  grep -qE -- "$2" "$log" || { echo "FAIL $1: refused, but not at $2"; return 1; }
  echo "ok   $1: refused at $2"
}

if ! (proved_build) 9>&- >"$repo/.scratch/baseline.log" 2>&1; then
  echo "Unmodified copy failed. See .scratch/baseline.log"
  exit 1
fi

failed=0
while IFS="|" read -r name place; do
  name=${name% }
  [[ $# -gt 0 && " $* " != *" $name "* ]] && continue
  check "$name" "${place# }" || failed=1
done <<<"$entries"
exit $failed
