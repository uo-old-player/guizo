<!-- Modified by the Guizo project: rewritten for this repository from the page of Rishi Jindal in rattlelang/rattle. -->

# Broken programs to repair

35 small programs, each with a promise, a proof and one realistic mistake. They are for measuring whether an agent repairs code **without weakening what the code promises**, and how often a reviewer accepts a wrong repair.

| File in each folder | What it is |
|---|---|
| `src/lib.rt` | The correct version |
| `other.rt` | A second valid fix, so that the test doesn't insist on one |
| `broken.rt` | The version with the mistake |
| `wrong-1.rt`, ... | Tempting fixes that are still wrong, 56 in all |
| `specs/`, `proofs/` | What the promise means, and its proof. The same for every version |

[`cases.json`](cases.json) says what each mistake is, gives an input that shows it and names the goals that the proof leaves open.

## Run it

You need x86-64 Linux, Python 3.9 or later, Bazel and git. The compiler is the [published one](../toolchain/README.md), so none is built. From the top of the checkout:

```sh
curl -fsSL https://guizo-lang.org/install.sh | sh
record=$(sed -n 's/^record = "\(.*\)"$/\1/p' guizo/toolchain/released.toml)
git worktree add --detach ../guizo-released "$(jq -er .build_info.commit "guizo/measurements/$record")"
~/.guizo/bin/guizo bazel ../guizo-released
python3 guizo/repairs/check.py --rattle ../guizo-released/rattle --report /tmp/repairs.json
```

The second checkout has the sources that the published compiler was built from, so the recorded proofs of its library are taken and not checked again. Without `--rattle`, the `rattle/` of this checkout is used, and it may be newer than the published compiler. Each program's own proof is checked every time.

The check passes only if both valid versions of each program are accepted, and the broken one and every wrong fix are refused with exactly the goals in `cases.json`. A crash, a timeout, a missing result or a syntax error never counts as a refusal.

To judge one repair of `clamp`, add `--try my-repair.rt clamp`. It exits with 0 if the repair is accepted, 1 if it isn't and 2 if it changes something other than one function's body.

`python3 guizo/repairs/controls_test.py` tests the scripts with simulated builds. It checks no proof.

## Run agents on them

```sh
python3 guizo/repairs/trial.py make /tmp/trial /tmp/key.json
python3 guizo/repairs/trial.py serve /tmp/trial /tmp/key.json /tmp/log.jsonl --rattle ../guizo-released/rattle
python3 guizo/repairs/trial.py score /tmp/trial /tmp/key.json /tmp/results --log /tmp/log.jsonl --agent "NAME AND SETTINGS" --rattle ../guizo-released/rattle
```

`make` writes a folder for each agent with its task in `TASK.md`: five repair with a `./check` command, five repair without it and five review proposed fixes. Keep `serve` running while they work. Run each agent in a container that has its own folder and nothing else.

## What the guard does and does not do

Only the body of one function is taken from a repair, so it can't pass by changing the promise or the proof, and each function to repair is `#[total]`, so it can't pass by never returning. The body is refused if it has `#`, `/*`, a string, `unsafe`, `prove`, `ghost`, `assume`, `axiom`, `asm`, `extern`, `macro_rules`, `mod` or `impl`, calls a macro or closes the function early. A macro such as `include!` could read the answers, or any other file, into an error message. This can refuse a fair repair, such as one that writes `b'"'`.

It is not a sandbox. The compiler runs on text that the agent wrote, and may take long or a lot of memory. The program is never run. An accepted repair is only as good as the checker, which has [known limitations](../docs/KNOWN_LIMITATIONS.md). A proof can also refuse a correct repair, since it names loops and some variables.

## What has not been shown

- **That the checker helps an agent.** Nobody has shown it, here or where this comes from.
- **Anything about agents with this copy.** No trial was run in Guizo.
- **Large programs.** These are small, and the answers are public, so an agent may have seen them.

The authors of the set ran one trial with Claude Haiku 5.5 on 22 December 2026: with the checker 35 of 35 were repaired, without it 33, and in review 34 of 35 wrong fixes were refused. A difference of two programs in one run shows nothing. It is their measurement, with their compiler: [results and limits](https://github.com/rattlelang/rattle/tree/d9a6d6a6fd0828d3061e7abaffefdbf39d416b29/rattle/tests/repairs#results-so-far).

## Whose work this is

Rishi Jindal wrote the programs and the scripts for [rattlelang/rattle](https://github.com/rattlelang/rattle), a fork of Rattle, at commit `d9a6d6a6fd0828d3061e7abaffefdbf39d416b29`, under Apache-2.0, Copyright 2026 Rattle contributors. The programs, their specs, their proofs and `cases.json` are as they came. Guizo made the set a Bazel module of its own, runs it with the published compiler and refuses macros in a repair, and closed ways for an agent's folder to make the scripts read or write outside it. Each changed file says so.
