# rattle-template

Pure-Rattle **Mustache/Handlebars-style AST template compiler** and **HTML-escaped renderer** for the [Rattle](https://github.com/anthropics/rattle) programming language (`x86_64-linux`).

## Features

- **Compile-Once AST (`Template::compile`)** — Parses templates into a validated syntax tree upfront, catching unclosed tags, mismatched block closers, and duplicate `{{else}}` branches before rendering.
- **XSS-Safe by Default** — `{{ path.to.field }}` automatically escapes `&`, `<`, `>`, `"`, and `'`; `{{{ raw_field }}}` and `{{& raw_field }}` emit unescaped text explicitly.
- **Control Flow & Lexical Scope Stack** — Supports `{{#if cond}}...{{else}}...{{/if}}`, `{{#unless cond}}...{{else}}...{{/unless}}`, `{{#each list}}...{{else}}...{{/each}}` (with `{{this}}`, `{{@index}}`, `{{@first}}`, `{{@last}}`, and parent scope fallback), plus `{{! ... }}` comments.

## Bazel Usage

```python
bazel_dep(name = "rattle_template", version = "0.1.0")
git_override(
    module_name = "rattle_template",
    remote = "https://github.com/PraxisGrove/rattle-template.git",
    commit = "<COMMIT_SHA>",
)
```

## License

Apache-2.0
