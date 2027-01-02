# The site

The pages at <https://guizo-lang.org/>. The workflow [site.yml](../../.github/workflows/site.yml) builds them on every change that touches them, and publishes them from `main`.

They carry two proof checkers, compiled to WebAssembly: that of the base and that of the fork. The first page asks both about one false statement, [demo/Main.antt](demo/Main.antt), which the base accepts and the fork refuses. The page `check/` takes any proof. Both checkers run in the reader's browser, and no text leaves it.

## What the pages may say

A page says what the repository says, and [build.py](build.py) stops when two sources do not fit.

<!-- A list, because a table of these cells is wider than the page. Each item starts with: What. -->

- **The corrected faults, and the segments of the rattle**<br>**Where it comes from:** [corrections.toml](../registry/corrections.toml), the commit of each correction, and the last record of its tests. Those from before that registry are in [faults.toml](faults.toml)<br>**What stops the build:** A file that [policy.toml](../registry/policy.toml) declares belongs to none of them, or no record shows a correction as its commit has it
- **What was proved or measured**<br>**Where it comes from:** [evidence.toml](evidence.toml), and for what is measured again and again the last record of its kind<br>**What stops the build:** There is no such record, or an entry names a run that none of its records names
- **The programs of the first page, their mistakes and what the compiler said**<br>**Where it comes from:** [demos.toml](demos.toml) names the function and the mistakes. The code is read from the tree, and the words of the compiler from the last record of the run<br>**What stops the build:** A mistake no longer applies to the function, or the last run did not refuse it with the words that its file asks for
- **The page of the programs**<br>**Where it comes from:** The list of [guizo/programs](../programs/README.md), [programs.toml](programs.toml) for the groups, and [figures.toml](../registry/figures.toml) for the numbers<br>**What stops the build:** A program of the tree is in no group, or the mistakes of the groups are not all those of the last run
- **The page of the changes**<br>**Where it comes from:** [CHANGELOG.md](../../CHANGELOG.md), and the files of [guizo/changes](../changes)<br>**What stops the build:** It has a line of a kind that the site does not know
- **How large the part is that has to be right**<br>**Where it comes from:** The files that [trusted-base.toml](../registry/trusted-base.toml) names, whose lines are counted<br>**What stops the build:** A part has no file
- **Every number that grows**<br>**Where it comes from:** [figures.toml](../registry/figures.toml), which says where each one is read<br>**What stops the build:** A page asks for a number that is not there
- **What the two checkers print about the statement**<br>**Where it comes from:** [demo/ask.mjs](demo/ask.mjs), run in the same workflow<br>**What stops the build:** The base does not accept it, or the fork does not refuse it
- **How far the checkers can be trusted in a browser**<br>**Where it comes from:** [checker/compare.mjs](checker/compare.mjs), run on the module that is published<br>**What stops the build:** An answer differs from that of the native checker of the same commit, or a false statement is accepted
- **The program that splits a price, and its refusal**<br>**Where it comes from:** [the example](../examples/installments/README.md) and the record of its run<br>**What stops the build:** The example no longer has the line that the recorded mistake changes
- **Where a vulnerability is reported, in `.well-known/security.txt`**<br>**Where it comes from:** [SECURITY.md](../../SECURITY.md) · **What stops the build:** It has no address to write to
- **The compiler that can be installed, and `install.sh`**<br>**Where it comes from:** [released.toml](../toolchain/released.toml), the record that it names, and the commands of [its page](../toolchain/README.md)<br>**What stops the build:** The record lacks an archive, the page of the toolchain lost a command, or the second build of the compiler gave another file

So a new correction is on the site as soon as the registry and a record of its tests have it, and the rattle grows by a segment with every fifth. A new record of a run changes what the site says of it. Nobody writes a number twice.

The page of the repository, [.github/README.md](../../.github/README.md), speaks as the site does, and from the same sources. The site is built at every merge, but the forge shows that page as the tree has it. So it is written into the tree, from [pages/repository.txt](pages/repository.txt), with its two links that are cut as blocks, the list of [FEATURES.md](../docs/FEATURES.md) from [features.toml](../registry/features.toml), and the numbers of the other pages of `guizo/docs`. The pictures that count the corrections are not in the tree: the page takes them from the site, so a correction changes no picture here:

```bash
python3 guizo/tools/run.py refresh
```

A number that every correction changes does not go there. It stands on the site alone, and the pages of the tree lead to it, so that two corrections do not change the same line.

[written.py](written.py) does it. `docs-check` runs on every change and fails when one of those files is not what this command writes.

## The folders

<!-- A list, because a table of these cells is wider than a phone. Each item starts with: Path. -->

- **[pages/](pages/home.html)**<br>The text of each page. `{{name}}` is a value that `build.py` gives, or a number of [figures.toml](../registry/figures.toml), which has `{{name:words}}` too
- **[site.css](site.css), [js/](js/home.js)**<br>The style and the scripts, with no library and no step that compiles them
- **[programs.py](programs.py), [changes.py](changes.py), [wording.py](wording.py)**<br>What `build.py` takes from the programs and from the changelog, and how text and code are set
- **[js/models.js](js/models.js)**<br>Models of the programs of the first page, which the reader tries. Nothing is proved about them. `test/e2e.mjs` compares them with the records
- **[woodcut.py](woodcut.py)**<br>Draws the snake, the rattle and the bell as SVG, in the manner of the woodcuts of the *literatura de cordel*
- **[preview.py](preview.py)**<br>Builds the pages without the checkers, to look at a change
- **[written.py](written.py)**<br>Writes the page of the repository and what else says again what another file says first
- **[banner.py](banner.py)**<br>Prints the pictures of the page of the repository, for the light and for the dark, with the animal of `woodcut.py`. A picture there can load no font, so its words are outlines: [letters.py](letters.py) wrote them into [letters.json](letters.json)
- **[fonts/](fonts/subset.py)**<br>The three fonts, cut to the letters that the pages use, with their licenses
- **[checker/](checker/build.sh)**<br>Builds the checker for the browser, with a patch that is applied to a copy of the sources, and compares it with the native one. A test in `guizo/tools/tests/test_site.py` fails when the patch no longer fits the sources
- **[demo/](demo/Main.antt)**<br>The statement of the first page
- **[test/](test/e2e.mjs)**<br>Opens every page in Chrome, in light, in dark and on a small screen, and uses both checkers as a reader would

The checker for the browser, the editor and the report of an answer come from [rattle-tab](https://github.com/yacinealloul/rattle-tab), by Yacine Alloul, under Apache-2.0. Each file says what it took. [NOTICE](../NOTICE) lists them.

## The address

`guizo-lang.org` is registered with Cloudflare, in an account that is the project's own, and is renewed each year on 24 December. Cloudflare answers for its DNS, which is signed, and stands aside for the pages: the name and `www` lead to GitHub Pages without its proxy, since GitHub has to be reached under the name to renew the certificate.

The address is written once, in `ADDRESS` of [build.py](build.py). The first releases name an older one, `cfigueiroa.github.io/guizo/`. Its front page has answered 404 since the project moved to the account `guizo-lang`, while `install.sh` there still led here on 2026-12-28. Nothing in the project counts on that address.

Mail to `security@` and `hello@` is passed on to the maintainer. No mail is sent from the name, and its DMARC record asks others to refuse what claims to be.

## Building it

To see a change to a page or to the style, a preview is enough. It needs Python 3.11 or later and no checker:

```bash
python3 guizo/site/preview.py /tmp/preview
python3 -m http.server -d /tmp/preview
```

It is then at <http://localhost:8000/>. In a preview a stand-in takes the place of the two checkers: they do not answer, on the first page and on `check/`, and the numbers about them are invented. Each page says so in its first line. The clone has to be a full one, because the pages read the history. With Node and Chrome, `node guizo/site/test/e2e.mjs /tmp/preview /tmp/pictures --without-checkers` tries the pages. It ends by removing `card.html` from the folder.

The site itself needs both checkers.

Python 3.11 or later builds the pages, and Node 26 runs the rest. The checkers need the Rust toolchain of `antt/rust-toolchain.toml`, and take about twenty minutes each on four processors.

```bash
base=3237c1496bb7566637d2bacf51c67d8c984d4e56
for name in base guizo; do
  if [ "$name" = base ]; then commit=$base; else commit=HEAD; fi
  guizo/site/checker/build.sh "$commit" "/tmp/checkers/$name"
  node guizo/site/checker/compare.mjs "/tmp/checkers/$name" "/tmp/compared/$name"
  cp "/tmp/compared/$name/comparison.json" "/tmp/checkers/$name/"
done
node guizo/site/demo/ask.mjs /tmp/checkers /tmp/answers.json
python3 guizo/site/build.py /tmp/site --checkers /tmp/checkers --answers /tmp/answers.json
node guizo/site/test/e2e.mjs /tmp/site /tmp/pictures
```

The tests of `build.py`, and of the links and the markup of the pages, need none of that and run with the other tests of the tools: `python3 -m unittest discover -s guizo/tools/tests -p test_site.py`.

## What is not covered

- The comparison runs in Node, with the call stack that a browser gives. Another browser, or a smaller stack, may leave more proofs without an answer. No proof has got a different one.
- The test in a browser uses Chrome alone. Nobody has used the pages in Firefox or Safari and recorded it.
- The pages check proofs. They do not compile programs: the compiler is a program for Linux on x86-64.
- Nobody has tried the pages with a screen reader. The test covers the order of the headings, the names of links and buttons, and the contrast of the text.
