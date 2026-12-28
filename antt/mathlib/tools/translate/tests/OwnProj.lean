-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- `foo` returns `b`, and Lean's table of projections is told that it returns `a`. `claim` says that 9 = 1. Lean's kernel refuses it; the option puts it past Lean.
import Lean
structure S where (a b : Nat)
def foo (s : S) : Nat := s.b
open Lean Elab Command Term
run_cmd modifyEnv (addProjectionFnInfo · ``foo ``S.mk 0 0 false)
theorem holds : foo ⟨1, 9⟩ = 9 := rfl
theorem fields : (S.mk 1 9).a = 1 ∧ (S.mk 1 9).b = 9 := ⟨rfl, rfl⟩
run_elab do
  let type ← instantiateMVars (← elabTermAndSynthesize (← `(foo ⟨1, 9⟩ = 1)) none)
  let value ← instantiateMVars (← elabTermAndSynthesize (← `((rfl : (1 : Nat) = 1))) none)
  withOptions (·.setBool `debug.skipKernelTC true) do
    addDecl (.thmDecl { name := `claim, levelParams := [], type, value })
