# Glossary

For a reader who knows Rust and not proofs. Each entry gives the word's meaning in at most two sentences, then the text it comes from. A word that is not defined in these pages is not here.

## contract

A contract states what a function assumes and what it guarantees. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Contracts".

## requires

A `requires` clause is a condition that each verified caller must prove. Unlike an `assert!`, nothing checks it when the program runs. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Contracts", the table of clauses.

## ensures

An `ensures` clause states what the function promises about its result, which the clause calls `result`. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Contracts".

## goal

A goal is a fact that the compiler needs you to prove, and the build prints each open goal. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Proofs".

## tactic

A tactic is a procedure that searches for a proof of a goal; `grind_qf` searches with equalities and arithmetic. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Proofs".

## invariant

An invariant is a fact that holds on every iteration of a loop, and a type can have one that verified code keeps true for every value of the type. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), sections "Contracts" and "Proofs".

## measure

A measure is a function of the loop's state that decreases at each iteration or call, for a loop or recursive function that has to end; `length now.bytes - now.index` is one. Source: [the Rattle reference](../../rattle/docs/REFERENCE.md), section "A loop", and [the Rattle logic](../../rattle/logic/README.md), the bullet that begins "A proof sees its callees' contracts".

## lemma

A lemma is a proved statement, kept in a crate's `lemmas/` folder, that other crates can import. An admitted lemma, one taken without a proof, is not a proof. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Setting up a crate"; [the verification page](VERIFICATION.md), section "Rules", item 3.

## axiom

An axiom is a fact that is assumed without proof. Proofs can't use one by default; a crate can allow some in its Bazel file, such as classical logic. Source: [the Rattle guide](../../rattle/docs/GUIDE.md), section "Proofs", subsection "Axioms"; [the verification page](VERIFICATION.md), section "Rules", item 3.

## hole

A hole is a part of a proof that is missing, and a proof can't contain one. The threat model also uses the word for flaws, under "Known holes". Source: [the threat model of Rattle](../../rattle/docs/THREAT_MODEL.md), opening paragraph and section "Known holes"; [the reference of Rattle](../../rattle/docs/REFERENCE.md), section "Proofs", on `?`.

## kernel

The kernel is the part of AnTT that decides whether a proof is accepted, and it is part of the trusted base. Source: [the trusted computing base](TRUSTED_COMPUTING_BASE.md), section "For a claim about a verified program".

## verdict

A verdict is the report that `guizo prove` gives for a build that the compiler accepted: for a program with contracts, it says that they were proved, and it lists any axioms and notes on unusual options, such as changed limits or a small stack. A program without a contract also gets a verdict, which says that it is safe and nothing about what it prints; the verdict does not cover time, the operating system or the hardware. Source: [the toolchain page](../toolchain/README.md), section "What a verdict says"; [the Rattle reference](../../rattle/docs/REFERENCE.md), section "A crate".

## MIR

MIR is the compiler's intermediate code, and the proofs are about it. A bug in the front end that produces MIR is not covered by a proof. Source: [the page on proofs by hand](../../rattle/docs/BY_HAND.md), opening paragraph; [the known limitations](KNOWN_LIMITATIONS.md).

## false twin

A false twin is a second project that states something false about the same definitions; the checker must refuse that false statement, with exit status 1 and a line that names it. The proof gate of this repository counts a project only if it has one. Source: [the testing page](TESTING.md), section "What runs when AnTT or a proof changes".

## trusted computing base

The trusted computing base is what has to be right for a claim to hold, and a proof is only as right as the parts it trusts. Source: [the trusted computing base](TRUSTED_COMPUTING_BASE.md), opening paragraph.
