# Blood for VS Code

Full language support for the [Blood](https://blood-lang.org) programming language in VS Code, Cursor, Windsurf, and VSCodium.

## Features

- **Hybrid Language Server (`blood-lsp`) + native `blood lsp` fallback**
  - Live compiler diagnostics, hover, go-to-definition, document/workspace symbols, and folding ranges via `blood lsp`
  - Context-aware completions (`std.*`, struct fields, methods, `@derive`, `needs { ... }`, `fails { ... }`, implicit enum variants `.Some`/`.None`)
  - Workspace-wide find references and symbol rename
  - Signature help with active parameter tracking
  - Inlay hints for inferred `let` types and call-site parameter names (including `mut`/`move` reminders)
  - Quick-fix code actions (`let mut` -> `let`, `.len` -> `.len()`, `::` -> `.`, `@derive(Clone)` cleanup, test stub generation)
  - Full semantic tokens and document highlights (read/write)
  - Runnable CodeLenses above `test "..."` blocks and `pub fn main`
- **TextMate Syntax Highlighting & Snippets**
  - Official `source.blood` TextMate grammar (`blood.tmLanguage.json`) and bracket/comment configuration
  - Idiomatic Blood snippets (`pfn`, `fne`, `main`, `method`, `struct`, `enum`, `test`, `prop`, `provide`, `try`, `match`, `loop`, `race`, `package`)
- **Commands & Tasks**
  - `Blood: Run Test`, `Blood: Run All Tests`, `Blood: Run Package / File`, `Blood: Check Package`, `Blood: Lint Package`
  - Status bar switcher to toggle between `hybrid` (`blood-lsp`) and `native` (`blood lsp`) modes

## Installation

### Build and install `.vsix`

```sh
# 1. Install blood-lsp (optional; falls back to `blood lsp` automatically)
cargo install --path ../../server

# 2. Build and install the extension
npm install
npm run package
code --install-extension blood-0.1.0.vsix
```

Substitute `cursor`, `windsurf`, or `codium` for `code` as needed.

## Settings

| Setting | Default | Description |
| --- | --- | --- |
| `blood.server.mode` | `"hybrid"` | `"hybrid"` (`blood-lsp` + `blood lsp`) or `"native"` (`blood lsp` directly) |
| `blood.server.path` | `""` | Custom path to `blood-lsp` binary (auto-discovered on `PATH`, `~/.blood/bin`, `~/.cargo/bin`) |
| `blood.executablePath` | `"blood"` | Path to the `blood` compiler binary |
| `blood.server.extraArgs` | `[]` | Extra CLI flags passed to the language server |
| `blood.inlayHints.typeHints` | `true` | Show inferred types for unannotated `let` bindings |
| `blood.inlayHints.parameterHints` | `true` | Show call-site parameter names and `mut`/`move` hints |
| `blood.codeLens.enable` | `true` | Show runnable CodeLenses above `test` blocks and `main` |
| `blood.trace.server` | `"off"` | Trace JSON-RPC traffic (`off`, `messages`, `verbose`) |

## License

MIT — Copyright (c) 2026 Chetan Conikee (`conikeec`). Syntax grammar derived from `anomalyco/blood` under MIT.
