# Nexsim VHDL (Zed Extension)

VHDL language support for Zed powered by [`nex-lsp`](https://github.com/matricy/nexsim-releases/wiki/nex-lsp) from [Nexsim](https://nexsim.dev).

## About Nexsim

**Nexsim** is a modern, unified EDA toolchain built for zero-friction hardware development — write HDL, simulate, verify, share, and iterate quickly from your editor, CLI, CI, web, or desktop, with workflows designed for both engineers and AI agents.

`nex-lsp` brings Nexsim's language services directly into the editor you already use, or pairs with the full Nexsim platform at [nexsim.dev](https://nexsim.dev).

## Language Support & Status

Full IEEE 1076-2008 coverage is not complete yet and is actively being expanded, so expect some unimplemented constructs to surface as informational diagnostics along the way. `nex-lsp` shares its VHDL front end with the Nexsim simulator, meaning every release brings new language features to both your editor and simulations at once.

See [Supported VHDL Features](https://nexsim.dev/docs/reference/supported-features/) and [Known Limitations](https://nexsim.dev/docs/reference/limitations/) for current coverage.

## Features

- Tree-sitter VHDL syntax highlighting via [`tree-sitter-vhdl`](https://github.com/jpt13653903/tree-sitter-vhdl)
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

## Links

- [nex-lsp Features & Setup Wiki](https://github.com/matricy/nexsim-releases/wiki/nex-lsp)
- [Supported VHDL Features](https://nexsim.dev/docs/reference/supported-features/)
- [Nexsim Simulator & Docs](https://nexsim.dev)
