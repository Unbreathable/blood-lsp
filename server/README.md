# blood-lsp (Server)

Rust implementation of the hybrid LSP 3.17 server for the Blood programming language.

## Architecture

- `src/upstream.rs` — Asynchronous stdio JSON-RPC client that launches `blood lsp` in the workspace root, streams `textDocument/publishDiagnostics`, and proxies compiler-exact queries (`hover`, `definition`, `documentSymbol`, `workspaceSymbol`, `foldingRange`).
- `src/parser.rs` — Blood-specific lexer and structural parser supporting `//` / `///` doc comments, raw/block/byte/C strings, `@` attributes, `namespace`, `pub`/`priv`, `fn Type.method`, `needs`/`fails`/`requires`/`ensures`, `struct`, `enum`, `trait`, `impl`, `service`, `layer`, `bundle`, `test`/`prop`, local `let` bindings, call sites, and identifier read/write occurrences.
- `src/stdlib.rs` — Blood stdlib & language knowledge base (`std.*`, prelude types, effect services, standard errors, built-in methods, keywords, and `@` attributes).
- `src/workspace.rs` — Multi-file `.blood` indexer with live open-document overlays and local/field/return-type inference.
- `src/formatter/` — Tree-sitter-based document formatting with gofmt-style layout.
- `src/features/` — Dedicated handlers for completions, hover, navigation, rename, signature help, code actions, inlay hints, semantic tokens, and CodeLenses.

## Build & Test

Initialize the pinned grammar with `git submodule update --init` from the repository checkout before building.

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```
