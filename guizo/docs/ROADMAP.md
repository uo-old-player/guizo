# Roadmap

Phases are ordered by dependency. Each has an exit criterion that can be checked. Dates are not promised.

<!-- A list, because a table of these cells is wider than the page. Each item starts with: Phase. -->

- **0. Foundation**<br>**Goal:** The fork exists, is honest about its provenance and checks itself.<br>**Exit criterion:** `guizo-checks` green on `main`; `antt-build` has measured one build.<br>**State:** Done on 2026-12-20
- **1. Baseline**<br>**Goal:** The original compiler is built and tested as published, before any change.<br>**Exit criterion:** One uninterrupted bootstrap with its checksum recorded; the two documented test commands run, with results recorded as they are.<br>**State:** The bootstrap is done and recorded. The two test commands ran on 2026-12-23, whole, and are recorded as they ended: no test failed. What is left is an uninterrupted second bootstrap, see [STATUS.md](STATUS.md#blocked)
- **2. Inventory**<br>**Goal:** The real capabilities of the base are known and reviewed.<br>**Exit criterion:** Eight inventory topics complete; every top finding survived an adversarial review or was corrected.<br>**State:** 8 of 8 written, 5 of 8 reviewed in full
- **3. Self sufficient builds**<br>**Goal:** Anyone can get a compiler without a day of work.<br>**Exit criterion:** A compiler artifact built by continuous integration, with a checksum that a second independent build reproduces.<br>**State:** Anyone can download one since 2026-12-23. The newest is the pre-release `v0.1.0-alpha.7`, of 2026-12-28, which two runs built with the same bytes ([page](../toolchain/README.md)). It started from the compiler of the base, not from nothing. That one was built from nothing, a second build, done in two runs, gave the same checksum on 2026-12-21, and so did three builds that had it for stage 1. Five projects of other people publish the same checksum for builds of their own ([table](TRUSTED_COMPUTING_BASE.md#the-compiler-of-the-base-built-by-other-people)). Nobody outside the project has built the published one yet. Of the checker alone, a contributor built the same bytes on a machine of their own ([page](TRUSTED_COMPUTING_BASE.md#the-checker-of-the-fork-built-by-someone-else))
- **4. First divergences**<br>**Goal:** Guizo starts to differ from Rattle, one recorded decision at a time.<br>**Exit criterion:** Each change has an ADR, a declared divergence and tests.<br>**State:** Started on 2026-12-22, with corrections of defects of the base, each with a test. [The page of the faults](https://guizo-lang.org/faults/) has them all
- **5. What Aegis needs**<br>**Goal:** The language can express and prove a network component.<br>**Exit criterion:** See the list below.<br>**State:** Started on 2026-12-23 with four parts that need no network: [the facts of a machine](../programs/host_facts/README.md), [the messages between a server and its agents](../programs/messages/README.md), [a command that has a time limit](../programs/time_limit/README.md), and [the registry of the machines](../programs/machines/README.md)
- **6. Port, prove, validate**<br>**Goal:** Verified components from other projects exist in Guizo.<br>**Exit criterion:** First ported primitive with a proof against its specification and a differential test against the original.<br>**State:** Started on 2026-12-23, with a SHA-256 that came already written and proved in Rattle. Its level is VALIDATED ([page](../programs/sha256/README.md)). No component has been ported from another language yet

## Candidates for phase 4

Each is a HYPOTHESIS until its ADR is accepted.

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Candidate. -->

- **AnTT on Windows and on macOS**<br>The tree checks out on Windows since 2026-12-23. Open Rattle builds and tests AnTT on both, and its changes can be taken as corrections are. For macOS its changes were taken on 2026-12-25, and the workflow `antt-arm64` asks for them by hand, when the forge has a machine to give ([TESTING.md](TESTING.md#antt-on-arm64)). Windows is open.
- **Proofs of the library in continuous integration**<br>Upstream's build rules say the library is to be proved in 8 GB (`rattle/bazel/proofs.bzl:57`), which a small machine has. Seven of its nine crates were proved on 2026-12-22, below a small program, in a step of 645 seconds on 4 logical processors ([SMALL_PROGRAM.md](SMALL_PROGRAM.md)). On 2026-12-23 the run that packed the compiler to download proved all nine, and a small program, in 657 seconds. What is missing is a workflow that does it when the library changes.
- **A published compiler binary**<br>Upstream publishes none, so every user pays the bootstrap. Accepted in [DECISIONS/0008](DECISIONS/0008-a-compiler-to-download.md), and done since 2026-12-23.
- **The corrections of upstream's defects that the fork can test**<br>Upstream merges none. [DECISIONS/0006](DECISIONS/0006-upstream-corrections.md), accepted, says which, in what order and with what proof. The four of its list, items 1440, 21, 376 and 193, are in, and so are others that its rules admit, eight and then thirty of them together by [DECISIONS/0007](DECISIONS/0007-corrections-in-a-lot.md): [DIVERGENCES.md](DIVERGENCES.md#current-divergences) has them all. The others wait for what that record asks of each.

## What Aegis needs from the language

From the inventory. Each line is a gap between what a privacy network needs and what the base can prove today.

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Need. -->

- **Constant time cryptography**<br>**State in the base:** Not provable.<br>**Source:** [inventory/02-mir-logic-proofs.md](inventory/02-mir-logic-proofs.md)
- **AES, SHA and carry-less arithmetic instructions**<br>**State in the base:** Not emitted by the compiler. Hand written assembly (`asm fn`) has no AES, SHA or ADX, and the search found no carry-less instruction in its logic, so only foreign code has them.<br>**Source:** [inventory/03-backend-bootstrap-tcb.md](inventory/03-backend-bootstrap-tcb.md)
- **Contracts about network input and output**<br>**State in the base:** A placeholder design. The network is not modelled.<br>**Source:** [inventory/02-mir-logic-proofs.md](inventory/02-mir-logic-proofs.md), [inventory/06-x86-model.md](inventory/06-x86-model.md)
- **Virtual network devices**<br>**State in the base:** Outside the proved model.<br>**Source:** [inventory/03-backend-bootstrap-tcb.md](inventory/03-backend-bootstrap-tcb.md)
- **Availability and bounds on time and memory**<br>**State in the base:** Not provable. A stack overflow is allowed at any call.<br>**Source:** [inventory/03-backend-bootstrap-tcb.md](inventory/03-backend-bootstrap-tcb.md)
- **Targets other than x86-64 Linux**<br>**State in the base:** None.<br>**Source:** [inventory/03-backend-bootstrap-tcb.md](inventory/03-backend-bootstrap-tcb.md)
- **A package registry**<br>**State in the base:** None. Projects consume a full checkout through Bazel.<br>**Source:** [inventory/07-build-test-tooling.md](inventory/07-build-test-tooling.md)
- **Cryptographic primitives**<br>**State in the base:** None in the library. Writing them in the language gives no constant time guarantee, and linking them as foreign code turns their contracts into axioms.<br>**Source:** [inventory/04-library-runtime-os.md](inventory/04-library-runtime-os.md)
- **Fast packet input and output**<br>**State in the base:** Sockets, blocking by default, and raw readiness calls exist. Batched calls are refused by the system call policy, `io_uring` is not among the calls it allows, and the library has no event loop.<br>**Source:** [inventory/04-library-runtime-os.md](inventory/04-library-runtime-os.md)
- **Functional contracts on sockets**<br>**State in the base:** A system call's contract says which call was made, for a caller that states which calls its program makes; any other caller learns only that such a call could give the result. Of a stream's reads and writes, only a bound on the count is stated.<br>**Source:** [inventory/04-library-runtime-os.md](inventory/04-library-runtime-os.md)
- **Dependencies**<br>**State in the base:** No package manager, build scripts or procedural macros. Each dependency is ported by hand.<br>**Source:** [inventory/01-language-surface.md](inventory/01-language-surface.md)

Only topics 02, 03, 04, 05 and 06 of the inventory have been reviewed in full, so every line of this list that cites another topic still rests on one reader.

## Standing work

- Follow the upstreams in [UPSTREAMS.md](UPSTREAMS.md). The workflow `upstream-watch` reports daily.
- Keep [STATUS.md](STATUS.md) true.
