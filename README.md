# Nexsim VHDL (Zed Extension)

VHDL language support for Zed powered by [`nex-lsp`](https://github.com/matricy/nexsim-releases/wiki/nex-lsp) from [Nexsim](https://nexsim.dev).

> **Early Access — Active Development:** Full IEEE 1076-2008 coverage is not complete yet, so some unimplemented VHDL constructs will surface as informational diagnostics ([Supported Features](https://nexsim.dev/docs/reference/supported-features/) · [Known Limitations](https://nexsim.dev/docs/reference/limitations/)). `nex-lsp` is built on the same VHDL front end as the [Nexsim](https://nexsim.dev) simulator — part of a unified modern EDA toolchain for engineers and AI agents — so language coverage expands across your editor and simulations together with every release.

## Features

- Live syntax, semantic, and cross-file diagnostics
- Hover documentation, Go to Definition, Find References, Document Highlights, and Rename
- Scope- and package-aware completion, Document Symbols, Semantic Tokens, and Folding Ranges
- Multi-file workspaces (zero-config `.vhd`/`.vhdl` discovery or `nex.toml`)

## Install

1. Install Zed's **VHDL** extension for `.vhd`/`.vhdl` file recognition and syntax highlighting.
2. Open Zed **Extensions** (`Cmd+Shift+X` / `Ctrl+Shift+X`) and install **Nexsim VHDL LSP**.
3. Open any `.vhd` or `.vhdl` file — `nex-lsp` downloads automatically if it is not already on your `PATH`.

## Configuration

`nex-lsp` is resolved in this order:
1. Explicit `lsp.nex-lsp.binary.path` in Zed `settings.json`
2. `nex-lsp` on `PATH`
3. Automatic download from [matricy/nexsim-releases](https://github.com/matricy/nexsim-releases/releases/latest)

To use only `nex-lsp` for VHDL files (or configure a custom binary path), add to Zed's `settings.json`:

```json
{
  "languages": {
    "VHDL": {
      "language_servers": ["nex-lsp"]
    }
  },
  "lsp": {
    "nex-lsp": {
      "binary": {
        "path": "/path/to/nex-lsp"
      }
    }
  }
}
```

## Links

- [nex-lsp Features & Setup Wiki](https://github.com/matricy/nexsim-releases/wiki/nex-lsp)
- [Supported VHDL Features](https://nexsim.dev/docs/reference/supported-features/)
- [Nexsim Simulator & Docs](https://nexsim.dev)
