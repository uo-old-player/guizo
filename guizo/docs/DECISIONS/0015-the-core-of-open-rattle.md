# 0015. The core of Open Rattle is taken whole, and a file is compared with it too

- Status: Accepted
- Date: 2026-12-30

## Context

- Open Rattle is another fork of the same commit of Rattle, under Apache-2.0. Its compiler, library, checker and models went on in months of work that this project would have had to do again, and much of what is corrected here was taken from it, one commit at a time.
- Between the base and commit `baaacaa7e96cc9c36f55fb147c0e0160cdd92664` of Open Rattle about 3,500 files differ. With one entry in the policy for each, nobody would read the list, and it would say the same reason 3,500 times (MEASURED, 2026-12-30: 4,303 files of this tree differ from the base, and 788 of them from that commit too).
- A list that nobody reads guards nothing. What has to stay in sight is what *this* project changed.

## Decision

- The folders `rattle`, `antt`, `skills` and the four models, with the files at the root, were taken as they stood at that commit, in one commit of this history: `3f03f9cf754d6c74850079884d8bc6b82adbb7dd`, a child of the base. A merge makes it a parent of this branch.
- `core_commit` and `core_origin` in [policy.toml](../../registry/policy.toml) name both commits. `provenance-check` compares each file with the base and with the core. A file that is as one of them has it needs no entry. A file that differs from both needs one, and the notice of this project, as before.
- A copyright line or a licence that the base had is still never lost, whoever changed the file. The core left one out, in `rattle/library/alloc/proofs/Slot/Laws.antt`, and it is back.
- The base stays the base: its tag, its history and the leak scan start where they did.

## What is promised

- That a file without an entry has the bytes of Rattle's base, or of the commit in this history that says that it is the core of Open Rattle. The first is a tag that upstream published. The second anybody can compare with `core_origin`.
- **Nothing about proofs.** The published compilers were proved, and the compiler of this tree was not: it was built without proofs, and its tests ran. No page may say more until a hosted run has.

## Consequences

- Taking a later core is one more commit under the old core, a merge, and two changed lines in the policy. Then every file that differs from both shows up by itself.
- Tests of corrections that stood in files of the core were lost in the merge, because the core has files of the same names. They are back in files of their own, whose names start with `guizo_`, and `registry-check` fails when a test that a correction names is not in the tree.
- A correction whose lines the core changed can no longer be taken out by going back to its old commit. It has a patch in guizo/registry/corrections/out that takes it out of the tree of today, and `registry-check` fails when the patch does not apply.

## Alternatives

- **An entry for each file.** True, and unreadable.
- **An owned path for the core.** Then no change of ours in it would need a reason.
- **To move the base.** The history of upstream, the tag and the notices are of Rattle's commit, and so is most of what the registry compares with.
