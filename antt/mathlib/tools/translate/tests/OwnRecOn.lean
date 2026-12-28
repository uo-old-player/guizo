-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0

-- After issue #1531. `S.recOn` has fewer levels than `S`.
import Lean
open Lean Elab Command
run_cmd liftCoreM do  -- declared by hand, so Lean adds no `recOn`
  let u := Level.succ (.param `u); let x := mkConst ``PUnit.unit [u]
  let s : Expr := mkConst `S [.param `u]
  addDecl (.inductDecl [`u] 0 [{ name := `S, type := .sort 0, ctors := [{ name := `S.mk, type := .forallE `h (mkApp3 (mkConst ``Eq [u]) (mkConst ``PUnit [u]) x x) s .default }] }] false)
theorem S.recOn {motive : S.{0} → Prop} (t : S.{0}) (h : ∀ x, motive (S.mk x)) : motive t := h rfl
theorem use (s : S.{0}) : True := S.recOn (motive := fun _ => True) s fun _ => trivial
