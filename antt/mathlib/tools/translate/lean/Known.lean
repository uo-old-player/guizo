-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0

/- Prints the lines of the file KNOWN that name a constant of Mathlib. `run.sh marks` gives it the names in the translator's source. -/
import Mathlib
open Lean

run_cmd do
  let some path ← IO.getEnv "KNOWN" | throwError "KNOWN isn't set"
  for s in ← IO.FS.lines path do
    if (← getEnv).contains s.toName then IO.println s
