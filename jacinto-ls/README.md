# `jacinto-ls`

The Jacinto language server. It speaks LSP over stdio and is consumed by the
`jacinto.nvim` plugin.

```sh
cargo build --release -p jacinto-ls
```

Run it with:

```sh
jacinto-ls --stdio
```

Neovim setup lives in [`editors/nvim`](../editors/nvim/README.md). The settings
namespace is `jacinto`.

The server publishes diagnostics and quick-fix code actions for Spanish prose
in Markdown and MDX, plain text, LaTeX, Typst, and Org buffers.
