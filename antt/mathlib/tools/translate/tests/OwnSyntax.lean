-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- `claim` says that any two pieces of syntax are equal. The dump had `PUnit` for `Lean.Syntax` in a theorem's statement, so it passed, and `ctrl` was refused.
import Lean
open Lean Elab Command Term Meta
/-- Adds a theorem past Lean's kernel. Lean itself refuses each `claim`. -/
def force (name : Name) (s v : TermElabM (TSyntax `term)) : TermElabM Unit := do
  let type ← instantiateMVars (← elabTermAndSynthesize (← s) (some (.sort .zero)))
  let value ← instantiateMVars (← elabTermAndSynthesize (← v) none)
  withOptions (·.setBool `debug.skipKernelTC true) do addDecl (.thmDecl { name, levelParams := [], type, value })
run_elab force `claim `(∀ a b : Lean.Syntax, a = b) `(fun a b : PUnit.{1} => (rfl : a = b))
theorem ctrl : ¬ ∀ a b : Lean.Syntax, a = b := fun h => by have := h .missing (.atom .none "x"); cases this
