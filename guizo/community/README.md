# Libraries of the community

People write good libraries in this language, each in a repository of its own. This folder has some of them, so that
they can be tested with each compiler of Guizo, and so that your program can use them from one place.

**They are the work of their authors, and not of Guizo.** Each one below says who wrote it, under which licence, and at
which commit it was taken. Its licence is in its folder. Thank its authors, and tell them of a fault in their code too.

- **What was looked at.** Each library was read in part before it came in, for its licence, for what it does with bad
  input, and for what its proofs say. AI agents did most of that reading. It was no audit.
- **What was tested.** Its own tests ran with the compiler of Guizo, in a box with no network. The numbers below are
  from that run.
- **What is proved.** The compiler takes these libraries without their proofs here. What the authors say that they
  prove is given in their name.

## Use one

The folder of a project is the root of its own labels: `//lib/json` in `rattle-libs` means `rattle-libs/lib/json`. Copy
the packages that you need, with their licence, and keep their paths.

To run the tests of all of them, or of some, with a toolchain that you unpacked:

```sh
docker pull ubuntu:24.04
python3 guizo/ci/projects.py TOOLCHAIN rattle /tmp/scratch --box ubuntu:24.04 guizo/community/coilson guizo/community/lz4
```

With `--box` the compiler and the tests run in a container with no network, and the `BUILD.bazel` files are parsed and
never run. Use it for every project that you did not read yourself.

## Add one

Name it in [community.toml](community.toml), clone it, and run [take.py](take.py). A file keeps the bytes of its origin. A
change goes to `fixes/FOLDER.patch`, and this page says that there is one. `take.py --check` finds any other change.
To take a folder again after its patch changed, put the folder back as it was, or remove it: `take.py` writes over no
change that it does not know.

This page shows a result only for the files that were measured. After a folder or its patch changes, run its tests
again, with `--results RUN`, and record them:

```sh
python3 guizo/community/take.py --record RUN --tested guizo/community --compiler "NAME AND VERSION"
```

<!-- take.py writes what is below this line -->

## [`args`](args)

Reads command line arguments into a derived struct, with subcommands, help text and error messages.

- **From:** [by77er/rattle-args](https://github.com/by77er/rattle-args), commit `e6c300c65dac`, by by77er
- **Licence:** Apache-2.0
- **Tests with Guizo:** It has none that run here. 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Reading arguments never panics and always ends, and accepts exactly the command lines of the grammar in specs/Grammar.antt, giving the values the grammar says. Guizo did not check it again.

## [`arrow`](arrow)

Columnar arrays and record batches with a small Arrow-like file format.

- **From:** [PraxisGrove/rattle-arrow](https://github.com/PraxisGrove/rattle-arrow), commit `587b47617b62`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 7 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A count in a damaged file no longer asks for more memory than the file could fill. Files: `src/lib.rt`

## [`bytes`](bytes)

Bounds-checked reading of bytes and integers with a cursor that does not move on failure.

- **From:** [MacHatter1/rattle-bytes](https://github.com/MacHatter1/rattle-bytes), commit `98c07161c89a`, by Rattle Bytes contributors
- **Licence:** MIT
- **Tests with Guizo:** 7 pass, and 3 libraries and programs compile. 1 of its targets need something that is not here, and were not tried. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Each read is total and, when enough bytes remain, returns exactly those bytes and advances the cursor; otherwise returns None or false and leaves it unchanged. Guizo did not check it again.

## [`centproof`](centproof)

Three proved functions on money in cents.

- **From:** [MdRaf1/centproof](https://github.com/MdRaf1/centproof), commit `0fdfd98f38f5`, by the centproof authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The three functions are total and match the money specification. Guizo did not check it again.

## [`clasp`](clasp)

Command line argument parser with help, colors, typo suggestions, shell completion and a runtime builder, in the style of clap.

- **From:** [clasp-rt/clasp](https://github.com/clasp-rt/clasp), commit `12a5faa4e1bc`, by clasp authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 29 pass, and 6 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** core, fmt, suggest and complete are #![total] (the checker accepts no panic and termination); no axioms found; the only stated contract seen is byte equality (core/src/parse.rt bytes_eq). Guizo did not check it again.

## [`cocircle`](cocircle)

Exact geometric in-circle test.

- **From:** [BackendCat/cocircle](https://github.com/BackendCat/cocircle), commit `2a398304d1c0`, by BackendCat
- **Licence:** MIT
- **Tests with Guizo:** 5 pass, and 5 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The sign of in_circle is exact. Guizo did not check it again.

## [`coilback`](coilback)

Base64, URL-safe Base64 and hex, with strict decoding.

- **From:** [iluebbe/coilback](https://github.com/iluebbe/coilback), commit `2199f4301d0b`, by the coilback authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 4 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Decoding what was encoded gives the original bytes, and Base64 decode accepts only what encode writes. Guizo did not check it again.

## [`coilbig`](coilbig)

Arbitrary precision unsigned and signed integers.

- **From:** [iluebbe/coilbig](https://github.com/iluebbe/coilbig), commit `c2ae22abfa47`, by the coilbig authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 8 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Addition, subtraction, multiplication, division, powers, gcd, modular inverse, square root and radix conversion match their specification. Guizo did not check it again.

## [`coilcsv`](coilcsv)

Reads and writes CSV with a chosen separator.

- **From:** [iluebbe/coilcsv](https://github.com/iluebbe/coilcsv), commit `7cdfec506d33`, by the coilcsv authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Reading accepts exactly the CSV of the grammar, and what is written reads back, for a valid separator. Guizo did not check it again.

## [`coildate`](coildate)

Gregorian calendar dates: day numbers, weekdays, YYYY-MM-DD.

- **From:** [iluebbe/coildate](https://github.com/iluebbe/coildate), commit `8b7fda01b8ae`, by the coildate authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The code matches a calendar specification that counts days, and reading and writing agree. Guizo did not check it again.

## [`coildiff`](coildiff)

Shortest edit script between two slices (Myers).

- **From:** [iluebbe/coildiff](https://github.com/iluebbe/coildiff), commit `1a052f1c72b8`, by the coildiff authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The script turns old into new and no script has fewer changes. Guizo did not check it again.

## [`coilmend`](coilmend)

Reed-Solomon over GF(256): parity, filling gaps and mending errors.

- **From:** [iluebbe/coilmend](https://github.com/iluebbe/coilmend), commit `359ba97071dc`, by the coilmend authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 6 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Parity gives a codeword, codewords differ in more than count places, and fill and mend are sound and complete for words up to 255 bytes. Guizo did not check it again.

## [`coilproto`](coilproto)

Protocol Buffers wire format.

- **From:** [iluebbe/coilproto](https://github.com/iluebbe/coilproto), commit `d060e380b7cb`, by the coilproto authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 8 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Bytes have at most one reading and written varints use the fewest bytes. Guizo did not check it again.

## [`coilregex`](coilregex)

Byte regular expressions without backtracking, leftmost-longest.

- **From:** [iluebbe/coilregex](https://github.com/iluebbe/coilregex), commit `5699f986b129`, by the coilregex authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 4 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Every pattern of the grammar is read and no other, and find returns the first and longest match. Guizo did not check it again.

## [`coilroute`](coilroute)

Shortest routes in a graph with non-negative costs (Dijkstra).

- **From:** [iluebbe/coilroute](https://github.com/iluebbe/coilroute), commit `d724289617b8`, by the coilroute authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The route found is a route of the graph and the search keeps its invariant of least cost. Guizo did not check it again.

## [`coilson`](coilson)

Strict JSON reader and writer with a depth limit of 128.

- **From:** [iluebbe/coilson](https://github.com/iluebbe/coilson), commit `21ad7073eb42`, by the coilson authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 8 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** read(write x) gives x for valid numbers and nesting up to 128. Guizo did not check it again.

## [`coiltile`](coiltile)

Writes QR codes.

- **From:** [iluebbe/coiltile](https://github.com/iluebbe/coiltile), commit `ef6040b017b4`, by the coiltile authors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 9 pass, and 3 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** A reader recovers the text from the codewords and from the picture, the code matches the specification and the chosen mask has the least penalty. Guizo did not check it again.

## [`cron`](cron)

Parses and matches five-field cron expressions.

- **From:** [telotonet/rattle-cron](https://github.com/telotonet/rattle-cron), commit `bcb612736e31`, by telotonet
- **Licence:** Apache-2.0
- **Tests with Guizo:** 8 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Matching equals the specification and next_in_day returns the first matching minute of the day. Guizo did not check it again.

## [`dns`](dns)

DNS wire format: names, questions and records.

- **From:** [safdafang/rattle-dns](https://github.com/safdafang/rattle-dns), commit `a9a72e0f6465`, by safdafang
- **Licence:** Apache-2.0
- **Tests with Guizo:** 5 pass, and 5 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Compression pointers cannot loop, names respect RFC 1035 bounds and record data stays inside the packet. Guizo did not check it again.

## [`fin`](fin)

Money, allocation, ledger, lots and settlement primitives.

- **From:** [apenugon/rattle-fin](https://github.com/apenugon/rattle-fin), commit `89314aea9925`, by apenugon
- **Licence:** Apache-2.0
- **Tests with Guizo:** 64 pass, and 6 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Operations are total, with no axioms and no unproved modules. Guizo did not check it again.

## [`geo`](geo)

Geohash, haversine distance, point-in-polygon and line simplification.

- **From:** [PraxisGrove/rattle-geo](https://github.com/PraxisGrove/rattle-geo), commit `692781730f6c`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`hangul`](hangul)

Korean Hangul utilities: take syllables apart and put them together, keyboard layout conversion, pronunciation and number reading.

- **From:** [kmsk99/rattle-hangul](https://github.com/kmsk99/rattle-hangul), commit `24dbc054dd80`, by kmsk99; es-hangul © 2024 Viva Republica, Inc
- **Licence:** MIT
- **Tests with Guizo:** It has none that run here. 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Syllable composition and decomposition are inverses and match the Unicode formula, and number reading is injective below 10^20; agreement with official pronunciation rules is partial and documented. Guizo did not check it again.

## [`html-builder`](html-builder)

HTML builder that escapes all text and attribute values, blocks event handlers and srcdoc, and filters URL schemes.

- **From:** [jtrefry/rattle-framework-html](https://github.com/jtrefry/rattle-framework-html), commit `0a7abb942362`, by James Trefry
- **Licence:** MIT
- **Tests with Guizo:** 14 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Contracts prove that text() and attribute escaping append exactly the escaped text and append() concatenates the other markup. Guizo did not check it again.

## [`html5-parser`](html5-parser)

HTML5 tokenizer and tree builder that follows the WHATWG standard, with no dependencies.

- **From:** [olivetty/html5-parser](https://github.com/olivetty/html5-parser), commit `95132d547c65`, by olivetty; tables from the HTML Standard © WHATWG (Apple, Google, Mozilla, Microsoft)
- **Licence:** MIT (WHATWG data BSD-3-Clause)
- **Tests with Guizo:** It has none that run here. 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The proved .rt tokenizer and tree builder never abort and always terminate on any input; correctness of the tree is tested, not proved. Guizo did not check it again.

## [`ini`](ini)

INI and gitconfig style parser and writer.

- **From:** [PraxisGrove/rattle-ini](https://github.com/PraxisGrove/rattle-ini), commit `d5180583a6cd`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`lz4`](lz4)

LZ4 block and frame compression with xxHash32.

- **From:** [safdafang/rattle-lz4](https://github.com/safdafang/rattle-lz4), commit `a1ae4d6bf7ed`, by safdafang
- **Licence:** Apache-2.0
- **Tests with Guizo:** 7 pass, and 6 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Every slice index and cast is proved in bounds and compressed size bounds do not overflow. Guizo did not check it again.

## [`mark`](mark)

Markdown (CommonMark plus GFM) to HTML that is safe to put in a page, with raw HTML removed.

- **From:** [benelog/rattle-mark](https://github.com/benelog/rattle-mark), commit `47aa455f9baa`, by Sanghyuk Jung; goldmark © Yusuke Inuzuka; bluemonday © David Kitchen; The Go Authors
- **Licence:** MIT (ports MIT and BSD-3-Clause code)
- **Tests with Guizo:** 62 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** For every input the output is made only of fixed tags, escaped text and listed attributes with escaped values and relative/http/https/mailto URLs, and render never panics and always ends; matching CommonMark is tested, not proved. Guizo did not check it again.

## [`mqtt`](mqtt)

MQTT 3.1.1 and 5 packet codec with a stream framer.

- **From:** [PraxisGrove/rattle-mqtt](https://github.com/PraxisGrove/rattle-mqtt), commit `94db210496fd`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 2 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`msgpack`](msgpack)

MessagePack tokens without floats or extensions.

- **From:** [telotonet/rattle-msgpack](https://github.com/telotonet/rattle-msgpack), commit `36bc76179b31`, by telotonet
- **Licence:** Apache-2.0
- **Tests with Guizo:** 7 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The encoder computes exactly its specification; round trip of arbitrary bytes is explicitly not claimed. Guizo did not check it again.

## [`multipart`](multipart)

multipart/form-data parser and writer.

- **From:** [PraxisGrove/rattle-multipart](https://github.com/PraxisGrove/rattle-multipart), commit `462cbf466ec6`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 2 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`nats`](nats)

NATS client protocol codec.

- **From:** [PraxisGrove/rattle-nats](https://github.com/PraxisGrove/rattle-nats), commit `8e3c849c6878`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A line that starts with a space is read whole. Files: `src/lib.rt`

## [`opus`](opus)

Reads Ogg Opus files into Opus packets (no audio decoding), checks page CRCs and paces playback.

- **From:** [discordRT/opus](https://github.com/discordRT/opus), commit `57c84f07e655`, by VYRRON
- **Licence:** MIT
- **Tests with Guizo:** 43 pass, and 2 libraries and programs compile. 1 of its targets need something that is not here, and were not tried. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`protobuf`](protobuf)

Protocol Buffers wire format reader and writer with gRPC message framing.

- **From:** [PraxisGrove/rattle-protobuf](https://github.com/PraxisGrove/rattle-protobuf), commit `c4504980dc01`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`raft`](raft)

Deterministic Raft consensus state machine.

- **From:** [PraxisGrove/rattle-raft](https://github.com/PraxisGrove/rattle-raft), commit `e9d3f17a2435`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 8 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A follower commits no entry that the leader did not confirm, and term and index numbers from a peer can no longer overflow. A late refusal no longer stops a follower from catching up. Files: `src/lib.rt`

## [`raisedot`](raisedot)

Braille dot drawing in the terminal.

- **From:** [BackendCat/raisedot](https://github.com/BackendCat/raisedot), commit `3432b3b74afe`, by BackendCat
- **Licence:** MIT
- **Tests with Guizo:** 83 pass, and 17 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Shapes light the right dots and updates show the right frame if it fits. Guizo did not check it again.

## [`random`](random)

Unbiased range draws and shuffle from random words you supply.

- **From:** [martinshane/rattle-random](https://github.com/martinshane/rattle-random), commit `c3115a9246fe`, by Shane Martin
- **Licence:** 0BSD
- **Tests with Guizo:** 21 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** A draw is below the bound and equals the first accepted word. Guizo did not check it again.

## [`rason`](rason)

Strict JSON parser and serializer with typed decoding and borrowed strings.

- **From:** [relationalproof/rason](https://github.com/relationalproof/rason), commit `5ac73b353ad2`, by Rason authors (relationalproof; LICENSE has no filled copyright line)
- **Licence:** Apache-2.0
- **Tests with Guizo:** 104 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Contracts prove that accepted numbers match the RFC 8259 number automaton, that the unchecked UTF-8 conversions are valid, and that float conversion returns a value only when finite; no postulate or axiom found. Guizo did not check it again.

## [`rattle-libs`](rattle-libs)

A family of libraries that share one way to read and write records. Formats: JSON, YAML, TOML, CBOR, Protocol Buffers, FlatBuffers and JSON Schema. Text: regular expressions, Markdown, Unicode, character sets and diffs. Pictures: JPEG, PNG, GIF, WebP, TIFF and BMP. And dates with time zones, Zstandard, gRPC, terminal apps, command lines, Mermaid and LaTeX.

- **From:** [johnpyp/rattle-libs](https://github.com/johnpyp/rattle-libs), commit `e5e4f1ad5a63`, by johnpyp
- **Licence:** Apache-2.0 OR MIT
- **Tests with Guizo:** 1610 pass, and 132 libraries and programs compile. 12 of its targets need something that is not here, and were not tried. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Small parts, such as which field of a record comes next, and the core of Base64. The rest is tested, and not proved. Guizo did not check it again.
- **Not here:** `lib/cryptography`. It is built on assembly for x86-64 that nobody read for this folder, and the tests here compile no foreign code. So `rattle_digest` and `fingerprint` of `lib/digest` do not build. Its xxHash and its older digests do. For SHA-2 and the like, see `guizo/stack/crypto`, which is experimental too.

## [`rattlesat`](rattlesat)

A SAT solver.

- **From:** [mmsbrggr/rattlesat](https://github.com/mmsbrggr/rattlesat), commit `7de1f4b45d96`, by Marcel Moosbrugger
- **Licence:** MIT
- **Tests with Guizo:** It has none that run here. 6 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The printed answer is correct, down to the executable, assuming the machine model. Guizo did not check it again.

## [`roaring`](roaring)

Roaring compressed bitmaps with serialization.

- **From:** [PraxisGrove/rattle-roaring](https://github.com/PraxisGrove/rattle-roaring), commit `33fc7fa63022`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 5 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A damaged bitmap is refused. Files: `src/lib.rt`

## [`sbe`](sbe)

Simple Binary Encoding messages and framing.

- **From:** [PraxisGrove/rattle-sbe](https://github.com/PraxisGrove/rattle-sbe), commit `5bf40ebc2df8`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`search`](search)

In-memory BM25 full text search with fuzzy matching.

- **From:** [PraxisGrove/rattle-search](https://github.com/PraxisGrove/rattle-search), commit `ec637cae44c3`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`semver`](semver)

Parses and compares semantic versions and checks exact, caret and tilde ranges.

- **From:** [Zdgsd/rattle-semver](https://github.com/Zdgsd/rattle-semver), commit `1901da7c5f47`, by Zdgsd
- **Licence:** Apache-2.0
- **Tests with Guizo:** 19 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The build proves the parser never reads out of bounds or overflows; version ordering is tested, not proved. Guizo did not check it again.
- **Changed here:** A version before a release stays out of a caret or a tilde range that does not name one of the same numbers. Files: `src/range.rt`, `src/tests.rt`

## [`sql`](sql)

SQL query builder with bound parameters for Postgres, MySQL and SQLite.

- **From:** [PraxisGrove/rattle-sql](https://github.com/PraxisGrove/rattle-sql), commit `8f58d6ee4c24`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 1 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`sqlite`](sqlite)

Reads and writes SQLite database files without the C library.

- **From:** [PraxisGrove/rattle-sqlite](https://github.com/PraxisGrove/rattle-sqlite), commit `68986ea2205b`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 6 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A damaged file gives an error, and not a panic or a search without end. Files: `src/lib.rt`

## [`stats`](stats)

Online moments, t-digest quantiles, divergences and sequential tests.

- **From:** [PraxisGrove/rattle-stats](https://github.com/PraxisGrove/rattle-stats), commit `a0aac80b0994`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 3 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`strict-der`](strict-der)

Strict canonical DER parser and encoder.

- **From:** [borovikovd/rattle-strict-der](https://github.com/borovikovd/rattle-strict-der), commit `cb76077ffc0a`, by strict_der contributors
- **Licence:** MIT
- **Tests with Guizo:** 12 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Only canonical lengths, booleans, bit strings and OIDs parse. Guizo did not check it again.

## [`sync`](sync)

Lock-free bounded queue, semaphore, cancellation token and circuit breaker.

- **From:** [PraxisGrove/rattle-sync](https://github.com/PraxisGrove/rattle-sync), commit `fc51bc3e643c`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** Not measured for these files.
- **What its authors prove:** Nothing.
- **Changed here:** Two writers at once no longer mix their pairs in `AtomicSeqCell`. That cell is not lock-free: a writer that stops in the middle of a write holds up the others and the readers. Files: `src/lib.rt`

## [`template`](template)

Mustache style templates with HTML escaping.

- **From:** [PraxisGrove/rattle-template](https://github.com/PraxisGrove/rattle-template), commit `5218c906a442`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 2 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.

## [`testing`](testing)

Deterministic property testing for bytes, integers and text, with shrinking and replay. In-memory readers and writers that inject short transfers and I/O errors from a script.

- **From:** [jrusso1020/rattle-pack](https://github.com/jrusso1020/rattle-pack), commit `b708903a6f95`, by James Russo and Rattle Pack contributors
- **Licence:** MIT
- **Tests with Guizo:** 23 pass, and 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Contracts in verified.rt prove the shrink step keeps the value in range, respects the attempt budget and keeps a failing input, and first_failure returns the first failing case. Guizo did not check it again.

## [`text-search`](text-search)

Small in-memory full-text index with weighted fields and BM25 ranking.

- **From:** [papaonlegs/rattle-search](https://github.com/papaonlegs/rattle-search), commit `fe1a976803b1`, by Farouk Umar
- **Licence:** MIT
- **Tests with Guizo:** It has none that run here. 2 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The library is total, and search returns the best k matching documents in order with the scores computed from the index tables; that the tables and the formula are right BM25 is only tested. Guizo did not check it again.

## [`tsdb`](tsdb)

Gorilla time series compression and a small in-memory series engine.

- **From:** [PraxisGrove/rattle-tsdb](https://github.com/PraxisGrove/rattle-tsdb), commit `df0769f84c1f`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 7 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A count in a damaged block no longer asks for more memory than the block could fill. A change of 64, 256 or 2048 in the interval between two points was read back wrong, and no longer is; a block with such a change, or with -64, -256 or -2048, is written otherwise than by the origin. The start of a bucket at the smallest timestamps stops at the smallest number, where it overflowed. Series with braces in their tags are no longer mixed, and a point written out of order is still found. Files: `src/lib.rt`

## [`unsatcert`](unsatcert)

Checks certificates that a CNF formula is unsatisfiable.

- **From:** [BackendCat/unsatcert](https://github.com/BackendCat/unsatcert), commit `8556d366aecc`, by BackendCat
- **Licence:** MIT
- **Tests with Guizo:** 54 pass, and 3 libraries and programs compile. 1 of its targets need something that is not here, and were not tried. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Ok from verify means no assignment satisfies the formula in the given DIMACS bytes. Guizo did not check it again.

## [`url`](url)

URL parser, percent encoding and query strings.

- **From:** [PraxisGrove/rattle-url](https://github.com/PraxisGrove/rattle-url), commit `54a6a598751f`, by PraxisGrove
- **Licence:** Apache-2.0
- **Tests with Guizo:** 2 pass, and 1 library or program compiles. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** Nothing.
- **Changed here:** A line break or another control character is refused. Files: `src/lib.rt`

## [`vc-diff`](vc-diff)

VCDIFF (RFC 3284) delta decoder.

- **From:** [Muhammad-B-Sayed/rattle-vc-diff](https://github.com/Muhammad-B-Sayed/rattle-vc-diff), commit `0a92df1c2543`, by Rattle VCDIFF contributors
- **Licence:** Apache-2.0
- **Tests with Guizo:** 22 pass, and 19 libraries and programs compile. Measured with the `rattle` with SHA-256 `2046049f8dcd`, in `ubuntu:24.04`.
- **What its authors prove:** The three x86-64 decoder cores match the reference. Guizo did not check it again.
