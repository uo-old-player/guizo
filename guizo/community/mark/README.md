# rattle-mark

Markdown to HTML that is safe to put into a page as it is, written in [Rattle](https://github.com/anthropics/rattle).

```rust
let html: String = rattle_mark::render("**Hello**, <script>x</script> https://example.com");
```

`render` is the whole API.
It reads CommonMark with GitHub's extensions (tables, strikethrough, task lists and autolinks, bare URLs and addresses included), ends every line of a paragraph with a `<br>`, and never panics or recurses on its input.
The build proves that its HTML is safe, that it never panics and that it always ends, as [What is proved](#what-is-proved) says.

It was written for [til](https://github.com/benelog/til), a Today I Learned notebook on [Keratine](https://github.com/benelog/keratine), as a port of what that site did in Go.
It depends on nothing but Rattle's std, so any Rattle program can take it.

## What it writes

It follows goldmark 1.8 with its GFM extension and hard wraps, then bluemonday's policy for user content, and writes what the two write, byte for byte, except where noted below.
When it was written, it matched the Go pipeline on the 652 examples of the CommonMark spec, goldmark's 120 extension tests and til's 17 entries.
Its tests keep til's entries and about 200 cases by feature, each with the Go pipeline's output; the corpora were not kept.

- All text is escaped, and raw HTML is left out, blocks and inline tags alike.
- A link or an image keeps its URL only if that is relative or has the scheme `http`, `https` or `mailto`, so a `<script>` or a `javascript:` in Markdown copied from elsewhere goes no further.
- A link gets `rel="nofollow"`.
- A `title`, an `alt` or a code block's language is dropped if it has characters other than letters, numbers, white space and a few marks.
- An ordered list's first number and a table column's alignment are not written.

Where it differs from the Go pipeline is in the bounds it puts on hostile input:

- Block quotes and lists nest 64 deep, and a marker beyond that is text of a paragraph.
- The parentheses in a link's bare destination nest 32 deep.
- The definitions that reference links take add up to 100,000 bytes or to the length of the source, and a reference beyond that is text.
- Tables get 65,536 empty cells where rows are shorter than their header, and a row beyond that stays short.
- Where goldmark looks ahead from every marker, and so takes time that grows with the square of a line's or a block's length, this remembers what the look-ahead found, to the same result.

The doc comment of `src/lib.rt` has the full list.

## What is proved

Rattle's compiler checks proofs, and the build fails unless they hold.
These hold of `render` for every input.

- **The HTML is a list of safe pieces.**
  `render`'s contract is `ensures { specs.Safe result }`, and [`specs/Lib.antt`](specs/Lib.antt) says what `Safe` is.
  A piece is one of 52 fixed strings such as `<p>` and `</li>\n`, or text with `&`, `<`, `>`, `"` and `'` written as character references, or a tag `<a`, `<img` or `<code` with attributes from a list (`href`, `src`, `title`, `alt`, `class` and `rel="nofollow"`) whose values are escaped in the same way.
  So nothing in the Markdown can start a tag or end an attribute's value.
- **A link or an image has a safe URL.**
  An `href` or a `src` is written only if `specs.safe_url` holds of it.
  That URL has no white space and no control character, and it starts with `http:`, `https:` or `mailto:`, or has no `:` before its first `/`, `?` or `#`, so that a browser reads it as relative.
- **It never panics, and it always ends.**
  The crate is `#![total]`: no index is out of bounds, no number overflows, and every loop ends.

[`src/writer.rt`](src/writer.rt) is the only code that adds bytes to the page, and its type's invariant is `Safe`, so the parser and the renderer can only choose pieces.
The writer also checks a URL itself, after `url::sanitize` has rewritten it.
[`specs/Examples.antt`](specs/Examples.antt) has examples that the build computes, such as that `javascript:alert(1)` is no safe URL.

To see what is promised, read `specs/Lib.antt` and `render`'s contract in `src/page.rt`.
Nobody has to read `proofs/`, since the build checks them.

These are not proved.

- That the HTML is what CommonMark, goldmark or bluemonday would write.
  The tests check that, as before.
- That a loop's count of steps is enough.
  Of the 127 loops that aren't a `for`, 33 end by a count: those that walk a tree of nodes or take lines from a reader.
  The count starts at a bound which a right run doesn't reach, such as the number of nodes or the length of the source.
  If a bound were too small, the page would be cut short, and it would still be safe.
  When these counts were added, the code wrote the same bytes as the code before it on 77,898 inputs: the inputs of the tests, CommonMark's 652 examples, 4,000 Markdown files of other projects, those with other line endings, with tabs and cut in pieces, 62,000 random texts and 304 inputs built to nest deeply or run long.
- That memory is enough.
  Like any program, it stops if it runs out of heap or stack.

The proofs also trust what Rattle's own do: its checker, its front end and its library's contracts, as Rattle's `docs/THREAT_MODEL.md` says.

## Using it

Rattle has no package registry of its own, so a program is a Bazel module that takes this one by the commit of a [release](https://github.com/benelog/rattle-mark/releases):

```starlark
bazel_dep(name = "rattle_mark")
git_override(
    module_name = "rattle_mark",
    commit = "...",
    remote = "git@github.com:benelog/rattle-mark.git",
)
```

and names `@rattle_mark//:rattle_mark` in a crate's `deps`.

## Building

`user.bazelrc`, which stays out of git, says where Rattle is checked out:

```
common --override_module=rattle=/path/to/rattle/rattle
```

`bazel test //...` then builds the crate, checks its proofs and runs its tests.
The crate is in Rattle's Rust dialect.
A `.rs` file has no contract, and a `.rt` file, which starts with `#![dialect(Rust)]`, has some.
`specs/` has the definitions that the contracts use, `proofs/Invariants.antt` gives each loop its invariant and the number that gets smaller each time round, and `proofs/Lib.antt` has the few answers that the default tactic doesn't find.
A test may fail, so the tests are `#[partial]`: they are proved safe, and not proved to pass.

While you work on a proof, `bazel run //:rattle_mark.dev` checks only what changed, and gives no verdict.
`bazel test //:quick_test` runs the tests of the same code with no proofs, which takes seconds.

`tools/` holds what the port was made with: the Go pipeline it follows, the generator of its Unicode and entity tables, and the generator of its tests.
Bazel doesn't build them; `tools/README.md` says how to run them.

## License

rattle-mark is under the [MIT license](LICENSE).
Parts of it come from other projects, whose notices go with every copy:

| From | License | What |
|---|---|---|
| [goldmark](https://github.com/yuin/goldmark) 1.8.5 | MIT, [`LICENSE-GOLDMARK`](LICENSE-GOLDMARK) | The entity, case folding and URL tables in `src/tables.rs`, `tools/tables/ent_gen.go` and `tools/tables/fold_gen.go`, and the parser and the renderer, which are a port of its code |
| [bluemonday](https://github.com/microcosm-cc/bluemonday) 1.0.27 | BSD 3-Clause, [`LICENSE-BLUEMONDAY`](LICENSE-BLUEMONDAY) | The policy that `src/render.rs` and `src/url.rt` follow |
| [Go](https://go.dev) 1.27 | BSD 3-Clause, [`LICENSE-GO`](LICENSE-GO) | How `src/url.rt` reads and writes a URL, from `net/url`, and the Unicode classes in `src/tables.rs`, from `unicode` |
