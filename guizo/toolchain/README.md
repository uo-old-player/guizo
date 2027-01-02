# The Guizo toolchain

The compiler of Guizo with its library, proved and compiled, for x86-64 Linux. It proves and builds a small program in seconds. Without it you would build the compiler first, which takes hours from nothing, and use Bazel.

Guizo is an independent fork of [Rattle](https://github.com/anthropics/rattle), which Anthropic wrote. This is not made or endorsed by Anthropic. It is experimental: no person has audited it, and there are [known limitations](https://github.com/guizo-project/guizo/blob/main/guizo/docs/KNOWN_LIMITATIONS.md), among them false statements that the proof checker is known to accept. Do not rely on it for anyone's safety.

## Install

```sh
curl -fsSL https://guizo-lang.org/install.sh | sh
```

It needs a processor of the level x86-64-v3, which has AVX2, and `bash`, `tar`, `sha256sum` and either `zstd` or `gzip`, which nearly every distribution has. Everything goes in `~/.guizo`, or in the folder that `GUIZO_HOME` names, and nothing asks for a password. An update replaces that folder whole, so keep nothing of your own in it. To remove it, delete that folder, and `~/.cache/guizo`, where programs are built.

The script has the SHA-256 of the archive written in it, and stops before it unpacks an archive with another one. It is short, so you can read it first. You can also do by hand what it does: get `guizo-x86_64-linux.tar.zst` from [the release](https://github.com/guizo-project/guizo/releases), compare its SHA-256 with the one in `SHA256SUMS` there, unpack it, and move the folder to `~/.guizo`.

### Check it before it runs

With [the command of the forge](https://cli.github.com/), signed in, nothing has to run before you know where it comes from. Put the version that you want in place of `VERSION`:

```sh
gh release download VERSION --repo guizo-project/guizo --pattern guizo-x86_64-linux.tar.zst --pattern install.sh
gh attestation verify guizo-x86_64-linux.tar.zst --owner cfigueiroa --signer-workflow cfigueiroa/guizo/.github/workflows/toolchain.yml
GUIZO_ARCHIVE=$PWD/guizo-x86_64-linux.tar.zst sh install.sh
```

The second command checks a statement that the forge signed: which workflow made the archive, in which run and from which commit. The versions up to v0.1.0-alpha.7 were signed under the project's first address. For a later one, write `guizo-project` in place of `cfigueiroa`, both times. The third is the same script as above, with the archive that you have.

That command asks the forge for the statement. To check it without an account, or if the forge finds none, take the copy of v0.1.0-alpha.7 in [attestations](attestations/v0.1.0-alpha.7.jsonl), and add `--bundle v0.1.0-alpha.7.jsonl`. A later version has its own as `attestations.jsonl`, beside the archive. The signature is checked in the same way, so it does not matter who gave you the file.

The compiler runs on x86-64 Linux and makes programs for it. On Windows, use it inside WSL 2. It has not been tried there, nor in an emulator on another processor.

## Use

```sh
export PATH="$HOME/.guizo/bin:$PATH"
guizo run --proved ~/.guizo/examples/installments 10000 3
```

The example splits a price into parts, and promises for every price that the parts add up to it. This proves that, writes the program, and splits 10,000 cents in three: 33.34, 33.33 and 33.33.

| Command | What it does |
|---|---|
| `guizo new FOLDER` | Makes a folder with a small program, a promise and its proof, for you to change |
| `guizo check PROGRAM` | Names what is not proved, and writes no program. The next time it only checks what changed. With `--only NAME`, it checks the functions whose names begin so, and those that they use |
| `guizo prove PROGRAM` | Checks the proofs, and writes the program only if every one of them holds |
| `guizo build PROGRAM` | Writes the program and checks no proof, and says so |
| `guizo run PROGRAM [ARGUMENT]...` | Builds the program and runs it. With `--proved`, proves it first |
| `guizo test [FOLDER]` | Since v0.1.0-alpha.5. Runs the functions marked with `#[test]`. It proves nothing |
| `guizo bench [FOLDER]` | Since v0.1.0-alpha.5. Times the programs in `benches/` |
| `guizo profile [FOLDER]` | After v0.1.0-alpha.7. Runs the program with the `perf` of Linux, and shows which functions took the time |
| `guizo coverage [FOLDER]` | Since v0.1.0-alpha.5. Runs the program, or with `--test` the tests, and shows which lines ran |
| `guizo fuzz run TARGET` | Since v0.1.0-alpha.5. Gives a program in `fuzz/fuzz_targets/` inputs that it makes up, until one crashes it |
| `guizo show NAME` | After v0.1.0-alpha.7. Prints the declaration and the doc comment of a name of the project that you are in. With `--callers`, also each line that uses it |
| `guizo map [PATH]` | After v0.1.0-alpha.7. Prints what each file of the project declares, or the files of PATH |
| `guizo lint [FOLDER]` | After v0.1.0-alpha.7. Warns about unused names, code that never runs and the like. With `--deny`, a warning ends it with status 101 |
| `guizo tree` | After v0.1.0-alpha.7. Prints the packages that this one uses. With `--can`, what the code of each reaches, such as files or the network, with `--unsafe`, how often each has unsafe code, and with `--why PACKAGE`, which of them need it |
| `guizo clean` | After v0.1.0-alpha.7. Removes `target`, or with `--keep 2G` only its oldest files, until the rest has that size |
| `guizo fmt [FOLDER]` | After v0.1.0-alpha.7. Lays out the `.rt` files of a crate with the formatter of Rattle. With `--check`, only names those that would change |
| `guizo doc [FOLDER]` | After v0.1.0-alpha.7. Writes a page for each public module from its doc comments into `target/doc`. It compiles nothing |
| `guizo lsp` | After v0.1.0-alpha.7. The language server, which an editor starts: see [In your editor](#in-your-editor) |
| `guizo bazel CHECKOUT` | Prepares a checkout of Guizo, so that Bazel there neither builds the compiler nor proves the library again. It downloads the recorded proofs, a file of its own. They serve only the commit in `~/.guizo/COMMIT`: on other sources Bazel proves the library again |
| `guizo version` | Says which build this is |

`PROGRAM` is a source file, or a folder with `src/main.rt` and, where it has them, `specs/`, `lemmas/` and `proofs/`. `guizo --help` lists the options. The compiler itself is `~/.guizo/bin/rattle`. `~/.guizo/examples/hello.rt` is a program without a [contract](../docs/GLOSSARY.md#contract).

A crate has the name of its file or folder, and its proofs import what they are about by that name. When you copy a program to a folder with another name, give `guizo` the name that the proofs use, with `--name`.

`new`, `check`, `prove`, `build` and `run` handle one crate that uses the standard library. To prove more than one, use Bazel in a checkout.

`test`, `bench`, `profile`, `coverage`, `fuzz`, `fmt`, `lint`, `doc`, `show`, `map`, `tree` and `clean` need Python 3.11 or later. They came with v0.1.0-alpha.5. They call `cargo-guizo`, a second command in the same folder, which also takes packages with more than one crate. [Its page](https://github.com/guizo-project/guizo/blob/main/guizo/cargo/README.md) shows what each of them prints. A test tries the inputs that you wrote, and a proof covers all of them: only `check` and `prove` ask for a proof.

## See a proof fail

This puts a common mistake in a copy of the example. It forgets what is left when a price does not divide evenly:

```sh
cp -r ~/.guizo/examples/installments .
sed -i 's/total % count/0/' installments/src/main.rt
guizo prove installments
```

The compiler refuses it, names the promise that breaks, `nothing_is_lost`, and writes no program. `guizo run installments 10000 3` builds it without its proofs, and it loses a cent.

## Write your own

```sh
guizo new change
guizo run --proved change
```

This makes a folder with a program that gives change, proves it, and prints 750. Its promise is that nothing is kept: the price and the change add up to what was paid.

- Take the line with [`requires`](../docs/GLOSSARY.md#requires) out of `change/src/main.rt`. `guizo check change` then names the subtraction, because it can go below zero.
- Put the line back, and pay 1000 in `main` and not 2000. Now it names the call, because `main` has to show that enough was paid.

`check` names every [goal](../docs/GLOSSARY.md#goal) that is open, and says how to answer one in `proofs/`. It is quicker than `prove`, which gives the [verdict](../docs/GLOSSARY.md#verdict). The words that a contract uses go in `specs/`: `~/.guizo/examples/installments` has some. These teach the rest:

In the archives packed after v0.1.0-alpha.7 the manual comes with the compiler, and needs no network: `guizo guide` lists its pages, `guizo guide reference` prints one, `guizo guide glossary requires` prints a part of one, and `guizo guide overflow` says where a word stands.

- [The guide](https://github.com/guizo-project/guizo/blob/main/rattle/docs/GUIDE.md) to the language, and [the reference](https://github.com/guizo-project/guizo/blob/main/rattle/docs/REFERENCE.md) with its details.
- [The primer](https://github.com/guizo-project/guizo/blob/main/antt/docs/primer.md) on AnTT, the proof assistant that contracts and proofs are written in.
- [The skills](https://github.com/guizo-project/guizo/tree/main/skills), for an AI agent that writes them.

## In your editor

The archives packed after v0.1.0-alpha.7 have a language server, `bin/guizo-lsp`, which `guizo lsp` starts. It is **EXPERIMENTAL**: it was built with the compiler of the archive, no proof of it was checked, and it is the [`lsp` of Open Rattle](https://github.com/guizo-project/guizo/blob/main/guizo/stack/README.md#a-language-server-for-programs), changed. It shows errors as you type, goes to a definition, shows a declaration on hover, finds references, completes names and renames. Only the errors come from the compiler: all else goes by names, and not by types.

Open the folder of the program, the one that has `src/main.rt`. The errors are those of `guizo check .`, so a crate with only `src/lib.rt` gets none this way. The command runs in a copy of the folder that has the unsaved text, made of links: a command that writes to a file of it writes to yours, and `guizo check` writes to none. `guizo lsp --no-check` looks for no errors, and after `--` you can give another command.

The files for each editor are in `~/.guizo/editor`. The colors for Neovim, Helix, Sublime Text and Zed are those for Rust, which each of them has: a contract has the colors of whatever it looks like.

Neovim 0.11 or later takes the folder as a package. Vim takes the colors from it, and no server:

```sh
mkdir -p ~/.local/share/nvim/site/pack/guizo/start
cp -r ~/.guizo/editor/nvim ~/.local/share/nvim/site/pack/guizo/start/guizo
```

Helix, with `~/.guizo/bin` in the `PATH`:

```sh
mkdir -p ~/.config/helix/runtime/queries
cp -r ~/.guizo/editor/helix/queries/rattle ~/.config/helix/runtime/queries/
cat ~/.guizo/editor/helix/languages.toml >> ~/.config/helix/languages.toml
```

Sublime Text 4: copy `sublime/Rattle.sublime-syntax` to `Packages/User`, install the package `LSP`, and add to its settings what `sublime/LSP.sublime-settings` has.

Zed: copy `zed/settings.json` to `.zed/settings.json` in the folder of your program, and write your home folder in it. There a `.rt` file is one of Rust for Zed, and the server of Guizo takes the place of `rust-analyzer`.

VS Code: start it with `code --extensionDevelopmentPath=$HOME/.guizo/editor/vscode FOLDER`, and put these in your own settings, with the whole path of your home folder in place of `HOME_FOLDER`:

```json
"rattle-lsp.path": "HOME_FOLDER/.guizo/bin/guizo-lsp",
"rattle-lsp.check": ["HOME_FOLDER/.guizo/bin/guizo", "check", "."]
```

The packing speaks the protocol with the server, as an editor does: [lsp-try.py](https://github.com/guizo-project/guizo/blob/main/guizo/toolchain/lsp-try.py). **None of these editors was opened with these files.** Vim 9 was, for the colors, and the tests only read the others.

## What a verdict says

`guizo prove` ends well only when the compiler gave the program a verdict: its contracts were proved, for the source that you wrote. The proofs were checked by the compiler itself. AnTT's own checker, asked apart from the compiler, would say more, and that takes [a checkout](https://github.com/guizo-project/guizo/blob/main/rattle/README.md). What a verdict does not cover, such as time, the operating system and the hardware, is in Rattle's [THREAT_MODEL.md](https://github.com/guizo-project/guizo/blob/main/rattle/docs/THREAT_MODEL.md).

A program without a contract, such as `hello.rt`, can have a verdict too. It then says that the program is safe, and nothing about what it prints.

## What is in it

| Path | What it is |
|---|---|
| `bin/rattle` | The compiler |
| `bin/guizo` | The command above |
| `bin/guizo-lsp` | The language server. After v0.1.0-alpha.7 |
| `editor/vscode` | The extension for VS Code that starts it |
| `editor/helix`, `editor/nvim`, `editor/sublime`, `editor/zed` | The files for these editors. After v0.1.0-alpha.7 |
| `bin/guizo-fmt`, `bin/guizo-doc` | The formatter of Rattle and the page writer of `guizo/stack/docs`, built with no proof. After v0.1.0-alpha.7 |
| `bin/cargo-guizo` | The command that tests, measures and handles packages, in Python. Since v0.1.0-alpha.5 |
| `toolchain/root` | The logic, and the library in compiled form with its contracts and theorems |
| `toolchain/steps` | The three commands of a proof, as Bazel runs them, with blanks for the program |
| `guide/` | The manual, which `guizo guide` prints. After v0.1.0-alpha.7 |
| `examples/` | A program of Rattle's tests, and one of the fork |
| `new/` | What `guizo new` copies |
| `notices/`, `LICENSE`, `NOTICE` | The licenses, and whose work each part is |
| `SBOM.cdx.json` | What the compiler is made of, each part with its version and license, in the form of [CycloneDX](https://cyclonedx.org/). `guizo-x86_64-linux.cdx.json` of the release is the same file |
| `BUILD-INFO` | The commit, the run that built the compiler, the run that packed all this, and the checksums |
| `SHA256SUMS` | The checksum of each file |

## How it was made

1. The workflow [compiler-correction](https://github.com/guizo-project/guizo/blob/main/.github/workflows/compiler-correction.yml) built the compiler from the sources of the fork, with a compiler that the fork had built from nothing out of the sources of the base. It built itself again and came out equal, byte for byte. It has not been built from nothing itself.
2. The workflow [toolchain](https://github.com/guizo-project/guizo/blob/main/.github/workflows/toolchain.yml) took that compiler, and only because the folders of sources were the ones that it was built from. It proved the logic and the library with it, compiled the library, and packed the files that a proof and a build read.
3. The same workflow installed the archive on three other systems, Debian, Fedora and an older Ubuntu, and asked it there for what this page says: [try.sh](https://github.com/guizo-project/guizo/blob/main/guizo/toolchain/try.sh) has the questions.

`BUILD-INFO` has the addresses of both runs. The forge signs a statement of the run and the commit that made an archive, and `gh` checks it:

```sh
gh attestation verify guizo-x86_64-linux.tar.zst --owner cfigueiroa --signer-workflow cfigueiroa/guizo/.github/workflows/toolchain.yml
```

For a version after v0.1.0-alpha.7, write `guizo-project` in place of `cfigueiroa`, both times.

It signs `SBOM.cdx.json` for the archive too. With `--predicate-type https://cyclonedx.org/bom` the same command checks that one.

## Whose work this is

The compiler, the library and nearly all of what is here are Rattle's. The corrections of the fork are the work of many people, and [the list](https://github.com/guizo-project/guizo/blob/main/guizo/docs/DIVERGENCES.md#current-divergences) names them.

rattleup, a project that is no longer on GitHub, packed Rattle in this way first. How to prove a program without Bazel, the layout of the folder and the order of the packing are its authors' work, under the Apache License 2.0. The fork's part is the command `guizo`, the tests, and packing its own compiler.

`cargo-guizo` is `cargo rattle` of [Open Rattle](https://github.com/openrattleorg/rattle), changed to work with this compiler, under the same license. [Its page](https://github.com/guizo-project/guizo/blob/main/guizo/cargo/README.md#whose-work-this-is) names its authors.
