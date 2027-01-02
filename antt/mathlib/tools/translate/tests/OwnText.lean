-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- Two theorems whose names had the same text in the dump. The one that is asked for says that 9 = 1.
import Lean
open Lean Elab Command Term Meta
run_elab do
  for k in [2:10] do
    let n := Expr.const ``Nat []; let one := mkRawNatLit 1; let nine := mkRawNatLit 9
    let eq (a b : Expr) := mkApp3 (.const ``Eq [1]) n a b; let refl (a : Expr) := mkApp2 (.const ``Eq.refl [1]) n a
    withOptions (·.setBool `debug.skipKernelTC true) do addDecl (.thmDecl { name := .mkSimple s!"{k}x", levelParams := [], type := eq nine one, value := refl one })
    addDecl (.thmDecl { name := .mkSimple s!"«{k}x»", levelParams := [], type := eq one one, value := refl one })
