# Nexsim VHDL (Zed Extension)

VHDL language support for Zed powered by [`nex-lsp`](https://github.com/matricy/nexsim-releases/wiki/nex-lsp) from [Nexsim](https://nexsim.dev).

## Features

- Tree-sitter VHDL syntax highlighting (`jpt13653903/tree-sitter-vhdl`)
- Live syntax, semantic, and cross-file diagnostics
- Hover documentation, Go to Definition, Find References, Document Highlights, and Rename
- Scope- and package-aware completion, Document Symbols, Semantic Tokens, and Folding Ranges
- Multi-file workspaces (zero-config `.vhd`/`.vhdl` discovery or `nex.toml`)

## Install

1. Open Zed **Extensions** (`Cmd+Shift+X` / `Ctrl+Shift+X`) and install **Nexsim VHDL**.
2. Open any `.vhd` or `.vhdl` file — `nex-lsp` downloads automatically if it is not already on your `PATH`.

## Configuration

`nex-lsp` is resolved in this order:
1. Explicit `lsp.nex-lsp.binary.path` in Zed `settings.json`
2. `nex-lsp` on `PATH`
3. Automatic download from [matricy/nexsim-releases](https://github.com/matricy/nexsim-releases/releases/latest)

To use a custom binary path, add to Zed's `settings.json`:

```json
{
  "lsp": {
    "nex-lsp": {
      "binary": {
        "path": "/path/to/nex-lsp"
      }
    }
  }
}
```

If you also have another VHDL language server installed (such as `vhdl_ls`), disable it in `settings.json` to avoid duplicate diagnostics:

```json
{
  "languages": {
    "VHDL": {
      "language_servers": ["nex-lsp", "!vhdl_ls"]
    }
  }
}
```

## Links

- [nex-lsp Features & Setup Wiki](https://github.com/matricy/nexsim-releases/wiki/nex-lsp)
- [Supported VHDL Features](https://nexsim.dev/docs/reference/supported-features/)
- [Nexsim Simulator & Docs](https://nexsim.dev)
