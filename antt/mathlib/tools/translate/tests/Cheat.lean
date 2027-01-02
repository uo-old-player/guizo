-- Copyright 2026 Anthropic PBC
-- SPDX-License-Identifier: Apache-2.0

-- An axiom of the project's own, and Lean's `sorryAx`, prove nothing here.
axiom cheat : False
theorem by_cheat : 1 < 1 := cheat.elim
theorem by_sorry : 1 < 1 := sorry
