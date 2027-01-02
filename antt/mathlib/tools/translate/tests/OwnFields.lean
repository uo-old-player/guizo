-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- Each type has two fields, and Lean's table of structures is told of one, or of none. The translator crashed. Each claim is false.
import Lean
open Lean Elab Command Term Meta
def force (name : Name) (s v : TermElabM (TSyntax `term)) : TermElabM Unit := do
  let type ← instantiateMVars (← elabTermAndSynthesize (← s) (some (.sort .zero)))
  let value ← instantiateMVars (← elabTermAndSynthesize (← v) none)
  withOptions (·.setBool `debug.skipKernelTC true) do addDecl (.thmDecl { name, levelParams := [], type, value })
inductive S | mk (a b : Nat)
inductive T | mk (a b : Nat)
inductive U (α : Type) | mk (a b : α)
theorem good : S.mk 1 9 = S.mk 1 9 := rfl
theorem differ : S.mk 1 9 ≠ S.mk 1 1 := fun h => by injection h with _ h; exact absurd h (by decide)
def S.a : S → Nat | .mk a _ => a
def T.a : T → Nat | .mk a _ => a
def U.a {α} : U α → α | .mk a _ => a
run_cmd modifyEnv fun env => registerStructure env { structName := ``S, fields := #[{ fieldName := `a, projFn := ``S.a, subobject? := none, binderInfo := .default }] }
run_cmd modifyEnv fun env => registerStructure env { structName := ``T, fields := #[] }
run_cmd modifyEnv fun env => registerStructure env { structName := ``U, fields := #[{ fieldName := `a, projFn := ``U.a, subobject? := none, binderInfo := .default }] }
run_elab force `claim `(S.mk 1 9 = S.mk 1 1) `((rfl : S.mk 1 1 = S.mk 1 1))
run_elab force `claimT `(T.mk 1 9 = T.mk 2 1) `((rfl : T.mk 2 1 = T.mk 2 1))
run_elab force `claimU `(U.mk 1 9 = U.mk 1 1) `((rfl : U.mk 1 1 = U.mk 1 1))
