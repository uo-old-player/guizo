-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- The dump writes `outParam a` as `a`, and it took the name of `f` for `outParam`. `claim` says that 1 + 8 = 1.
import Lean
open Lean Elab Command Term Meta
def defn (name : Name) (t v : Expr) : TermElabM Unit := addDecl (.defnDecl { name, levelParams := [], type := t, value := v, hints := .regular 1, safety := .safe })
def f : Name := .mkSimple "outParam\x00"
run_elab do
  let n := Expr.const ``Nat []; let one := mkRawNatLit 1; let nine := mkRawNatLit 9
  defn f (.forallE `n n n .default) (.lam `n n (mkApp2 (.const ``Nat.add []) (.bvar 0) (mkRawNatLit 8)) .default)
  let eq (a b : Expr) := mkApp3 (.const ``Eq [1]) n a b; let refl (a : Expr) := mkApp2 (.const ``Eq.refl [1]) n a
  addDecl (.thmDecl { name := `ctrl, levelParams := [], type := eq (.app (.const f []) one) nine, value := refl nine })
  let d := { name := `claim, levelParams := [], type := eq (.app (.const f []) one) one, value := refl one : TheoremVal }
  withOptions (·.setBool `debug.skipKernelTC true) do addDecl (.thmDecl d)
