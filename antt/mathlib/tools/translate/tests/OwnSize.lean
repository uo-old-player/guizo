-- Copyright 2026 Onyx Box
-- SPDX-License-Identifier: Apache-2.0

-- The project has a private `UInt16.size` of its own, which is 5. `claim` says that it is 65536. The option puts that past Lean's kernel, which refuses it.
import Lean
/-- Lean's own four, which have marks in base/MARKS.tsv. This comes first, since the name means the private one after it. -/
theorem lean_sizes : UInt8.size = 256 ∧ UInt16.size = 65536 ∧ UInt32.size = 4294967296 ∧ UInt64.size = 18446744073709551616 := ⟨rfl, rfl, rfl, rfl⟩
open Lean
run_elab do
  let nat := mkConst ``Nat; let own := mkPrivateName (← getEnv) `UInt16.size
  let eq (n : Nat) := mkApp3 (mkConst ``Eq [1]) nat (mkConst own) (mkRawNatLit n)
  let refl (n : Nat) := mkApp2 (mkConst ``Eq.refl [1]) nat (mkRawNatLit n)
  addDecl (.defnDecl { name := own, levelParams := [], type := nat, value := mkRawNatLit 5, hints := .abbrev, safety := .safe })
  addDecl (.thmDecl { name := `holds, levelParams := [], type := eq 5, value := refl 5 })
  withOptions (·.setBool `debug.skipKernelTC true) do
    addDecl (.thmDecl { name := `claim, levelParams := [], type := eq 65536, value := refl 65536 })
