# rattle-ini

Pure-Rattle **INI, `systemd` unit file, and `.gitconfig` parser & order-preserving writer** for the [Rattle](https://github.com/anthropics/rattle) programming language (`x86_64-linux`).

## Features

- **Flexible Dialect Support (`parse_ini`)** — Handles global unnamed keys, `[Section]` headers, `[section "subsection"]` headers, `=` and `:` key-value delimiters, `#` and `;` comments, quoted strings with escape sequences, and trailing `\` line continuations.
- **Multi-Value Keys (`get_all`, `append`)** — Preserves repeated directives (such as `systemd` `ExecStart=` / `Environment=`) alongside typed scalar helpers (`get`, `get_i64`, `get_u64`, `get_bool`).
- **Order-Preserving Serializer (`to_ini_string`)** — Emits deterministic, human-readable INI output preserving section and key insertion order.

## Bazel Usage

```python
bazel_dep(name = "rattle_ini", version = "0.1.0")
git_override(
    module_name = "rattle_ini",
    remote = "https://github.com/PraxisGrove/rattle-ini.git",
    commit = "<COMMIT_SHA>",
)
```

## License

Apache-2.0
