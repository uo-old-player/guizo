# Rattle & AnTT Extension for Zed

Provides Tree-sitter syntax highlighting, bracket matching, indentation, code outline, and **embedded AnTT contract injection** for:

- **Rattle (`.rt`)** — powered by `tree-sitter-rattle`, with live `antt` injection inside `requires { ... }`, `ensures { ... }`, `always { ... }`, `total_if { ... }`, `canceled { ... }`, `panics_only_if { ... }`, `spec { ... }`, `ghost { ... }`, `ghost field: { ... }`, `prove! { ... }`, and `asm fn ... for "..." { ... }`.
- **AnTT (`.antt`)** — powered by `tree-sitter-antt` (from `anthropics/rattle/antt/editors/tree-sitter`).

## Install in Zed (Dev Extension)

1. Zed fetches grammars by Git `repository` + commit `rev`. Initialize a local Git commit in each grammar directory (or host them in their own repos) and put their `file:///abs/path/...` URLs and commit SHAs in `extension.toml`:
   ```sh
   (cd ../tree-sitter-antt && git init && git add . && git commit -m init && git rev-parse HEAD)
   (cd ../tree-sitter-rattle && git init && git add . && git commit -m init && git rev-parse HEAD)
   ```
2. Open Zed, open the Command Palette (`Cmd+Shift+P` on macOS, `Ctrl+Shift+P` on Linux), run **`zed: install dev extension`**, and select this `zed-rattle/` directory.

Zed will automatically compile both `antt` and `rattle` Tree-sitter grammars to WebAssembly using WASI SDK and enable highlighting for `.rt` and `.antt` files immediately.

> If Zed's automatic WASI SDK download is slow or fails on your network, you can pre-install `wasi-sdk` and start Zed with `WASI_SDK_PATH=/path/to/wasi-sdk zed`.
> To inspect build logs if anything goes wrong, run **`zed: open log`** or start Zed with `zed --foreground`.
