# Blood for Zed

Tree-sitter syntax highlighting and hybrid Language Server (`blood-lsp` / `blood lsp`) extension for [Zed](https://zed.dev).

## Features

- **Tree-sitter syntax highlighting, outline, brackets, and indentation** backed by `anomalyco/tree-sitter-blood`
- **Automatic LSP discovery**:
  1. Uses `lsp.blood-lsp.binary.path` if explicitly configured in Zed `settings.json`
  2. Launches `blood-lsp` from `PATH` (bridging to `blood lsp` automatically)
  3. Downloads a prebuilt `blood-lsp` release binary from GitHub Releases when available
  4. Falls back seamlessly to native `blood lsp` if only the `blood` compiler is installed
- **Rich completion & symbol labels** with Blood syntax highlighting in Zed popups

## Install locally (Dev Extension)

```sh
# From editors/zed, initialize the parser and install the fork’s server
git -C ../.. submodule update --init
cargo install --locked --path ../../server
```

1. Open Zed and open the Command Palette (`Cmd+Shift+P` / `Ctrl+Shift+P`).
2. Run **zed: install dev extension**.
3. Select the `editors/zed/` directory of this repository.

## Build the WASM extension manually

```sh
rustup target add wasm32-wasip2
cargo build --target wasm32-wasip2 --release
```

## Zed Settings (`settings.json`)

```json
{
  "lsp": {
    "blood-lsp": {
      "binary": {
        "path": "/path/to/blood-lsp",
        "arguments": ["--blood-bin", "blood"]
      },
      "settings": {
        "blood": {
          "inlayHints": {
            "typeHints": true,
            "parameterHints": true
          }
        }
      }
    }
  }
}
```

To force Zed to use the built-in compiler `blood lsp` directly without `blood-lsp`:

```json
{
  "lsp": {
    "blood-lsp": {
      "binary": {
        "path": "blood",
        "arguments": ["lsp"]
      }
    }
  }
}
```

## License

MIT — Copyright (c) 2026 Chetan Conikee (`conikeec`). Tree-sitter query files (`languages/blood/*.scm` and `config.toml`) are sourced from `anomalyco/blood` under MIT.
