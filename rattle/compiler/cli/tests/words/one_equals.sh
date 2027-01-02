#!/bin/bash
# Copyright 2026 Rattle contributors
# SPDX-License-Identifier: Apache-2.0

# A NAME=PATH word with a second `=` can be split in two ways, so the file that is read may not be the one that is shown.
# The compiler has to refuse it rather than pick one.

set -uo pipefail
rattle=$PWD/$1
cd "$TEST_TMPDIR" || exit 1

printf 'fn main() {}\n' > 'shown=root.rt'
said=$("$rattle" build --unproved --crate-name shown --output out 'shown=shown=root.rt' 2>&1) && { echo "it was accepted"; exit 1; }
case $said in
    *'with one `=`'*) ;;
    *) echo "$said"; exit 1 ;;
esac
