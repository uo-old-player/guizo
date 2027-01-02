# Copyright 2026 Guizo project
# SPDX-License-Identifier: Apache-2.0

# What ../windows/std/compare.py needs to know to compare the programs that ran on ARM64 with what their tests ask for on x86-64.

# A panic and an overflow end with the same signals here: `ud2` becomes `udf`, and `int3` becomes `brk`.
STATUS = {}

# A program that prints something else on ARM64, for a reason of ARM64, and what it prints there.
DIFFERENT = {}

# A program that cannot be built for ARM64, or that fails there, as KEY: (CATEGORY, WHY). One that is here and passes is an error.
KNOWN = {}
