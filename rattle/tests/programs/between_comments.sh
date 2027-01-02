#!/bin/bash
# Copyright 2026 Caio Figueirôa
# SPDX-License-Identifier: Apache-2.0

# Runs one check of variants.sh alone, which takes much less time than all of them.
set -euo pipefail

# A compiler from before `--then-typing` refuses that word. guizo/ci/compiler-correction.sh runs this with
# such a compiler too, and there the word is taken out, so that the check itself is what fails.
if [[ $("$RATTLE" theorem --then-typing x 2>&1 || true) == *'unknown option `--then-typing`'* ]]; then
    mkdir -p "$TEST_TMPDIR/older"
    {
        echo '#!/bin/bash'
        echo 'words=()'
        echo 'for word; do [[ $word == --then-typing ]] || words+=("$word"); done'
        printf 'exec %q "${words[@]}"\n' "$(realpath -s "$RATTLE")"
    } > "$TEST_TMPDIR/older/rattle"
    chmod +x "$TEST_TMPDIR/older/rattle"
    export RATTLE=$TEST_TMPDIR/older/rattle
fi

VARIANTS=between_comments exec bash "$(dirname "$0")/variants.sh" "$@"
