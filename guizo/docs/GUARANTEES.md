# What is guaranteed

One page for whoever is about to rely on Guizo. Each line says how it is known: proved, tested, taken on trust, known to be false, or not known. The details are on the pages that it links.

## Proved, if what it rests on is right

| What | How far it goes | More |
|---|---|---|
| A program that `guizo prove` accepts keeps its [contract](GLOSSARY.md#contract), for every input. | The contract says what was asked of it and no more. The proof is about the [MIR](GLOSSARY.md#mir) that the compiler made of the source, and about what the executable does on a model of x86-64 and Linux. | [The programs with a proof](SECURITY_PROPERTIES.md#about-programs) |
| Such a program has no undefined behaviour. | As upstream states it, for a program without foreign code. | [Claims that are inherited](SECURITY_PROPERTIES.md#inherited-claims-not-re-checked-here) |
| An unproved program is not taken for a proved one. | `guizo prove` writes nothing unless every [goal](GLOSSARY.md#goal) is proved. It names each [axiom](GLOSSARY.md#axiom) that a proof uses, and refuses one that the caller did not allow with `--axiom`. `guizo build` checks no proof, and says so each time. | [The commands](../toolchain/README.md#use) |

## Tested, and not proved

A test shows what it looked at. Each of these can still be wrong elsewhere.

| What | What was tried | More |
|---|---|---|
| The compiler is right. | Of the tests that the tree has for it, 4,535 passed and one failed, which shows a known difference from Rust. No theorem covers the executable. | [Its tests](TESTING.md#what-runs-when-someone-asks-for-the-original-tests) |
| Each corrected fault stays corrected. | Every correction has a test that fails without it. The workflows ran each one with and without its correction, and run them again when the registry of corrections changes. | [The corrections](DIVERGENCES.md#current-divergences) |
| The [kernel](GLOSSARY.md#kernel) of the checker accepts nothing that it should refuse. | A second kernel, proved in AnTT, was asked about 101,930 changed proof terms and agreed on all. It also checked the library again. | [The tests of other projects](TESTING.md#what-runs-each-week-from-the-tests-of-other-projects) |
| The model is like the real machine. | Upstream's tests, often on an emulated processor. On 2026-12-30 Open Rattle's comparison ran 4,609 forms of x86-64 instructions on a real one, an AMD Ryzen 7 5800H, and none differed. ARM64 has not run. | [What upstream says](../../rattle/docs/THREAT_MODEL.md) |
| The programs of this repository do what other programs do. | The same inputs were given to both. | [The programs](../programs/README.md) |

## Taken on trust

If one of these is wrong, a proof can be accepted and the program still be wrong: AnTT, the front end that turns source into MIR, the definitions and the statements of the theorems, the contracts of the library, the model of the machine, the driver, the build, and the machine that runs it all. [Trusted computing base](TRUSTED_COMPUTING_BASE.md) says why for each, and [how many lines](TRUSTED_COMPUTING_BASE.md#how-large-it-is) it has. A contract about files or signals speaks of system calls: what Linux and the disk then do is trusted too.

## Known to be false

| What one may think | What is known | More |
|---|---|---|
| A proof that is accepted is always right. | Upstream's own record lists ways to a false statement that are open here too. | [Known limitations](KNOWN_LIMITATIONS.md#inherited-from-the-base) |
| The compiler reads the source as Rust does. | The base documents faults where it does not. Of the 67 that another project has a program for, 29 showed in the build that was asked, `v0.1.0-alpha.3`. | [The tests of other projects](TESTING.md#what-runs-each-week-from-the-tests-of-other-projects) |
| A proved program always ends as it should. | It may run out of stack, heap or threads. | [Not claimed by anyone](SECURITY_PROPERTIES.md#not-claimed-by-anyone) |

## Not known

- Whether a program takes the same time for every secret. Nothing here can show it, so nothing here is for secrets.
- Whether a person would find more: nobody has audited Guizo or its base.
- Whether a file survives a loss of power as it survives `kill -9`. Only the second was tried.
- Anything about ARM64, Windows and macOS as a target. The compiler to download has none but Linux on x86-64. The one that this tree builds also makes unproved programs for Windows and for Linux on ARM64, which recorded runs tried ([TESTING.md](TESTING.md#programs-for-windows-and-for-linux-on-arm64)), and for WebAssembly, by the pages of the core, which none did.

## Rule

A page of this project that claims a property links to its proof, to its run or to the line that says who claims it. A claim without one is a defect: please [report it](https://github.com/guizo-project/guizo/issues).
