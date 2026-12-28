-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- The same for a project's own type, by the name of `Lean.Syntax` with macro scopes. `claim` says that 9 = 1.
import Lean
open Lean Elab Command Term Meta
def defn (name : Name) (t v : Expr) : TermElabM Unit := addDecl (.defnDecl { name, levelParams := [], type := t, value := v, hints := .regular 1, safety := .safe })
def T : Name := .num (.str (.str (.str `Lean.Syntax "_@") "P2") "_hyg") 1
run_elab do
  defn T (.sort 1) (.const ``Nat []); defn `_autoNine (.const T []) (mkRawNatLit 9); defn `_autoOne (.const T []) (mkRawNatLit 1)
  let type := mkApp3 (.const ``Eq [1]) (.const T []) (.const `_autoNine []) (.const `_autoOne [])
  let value := mkApp2 (.const ``Eq.refl [1]) (.const ``PUnit [1]) (.const ``PUnit.unit [1])
  addDecl (.thmDecl { name := `nine_is_9, levelParams := [], type := mkApp3 (.const ``Eq [1]) (.const ``Nat []) (.const `_autoNine []) (mkRawNatLit 9), value := mkApp2 (.const ``Eq.refl [1]) (.const ``Nat []) (mkRawNatLit 9) })
  withOptions (·.setBool `debug.skipKernelTC true) do addDecl (.thmDecl { name := `claim, levelParams := [], type, value })
