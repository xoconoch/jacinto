# jacinto.nvim

Neovim integration for [Jacinto](https://github.com/xoconoch/jacinto), a Spanish
grammar and spelling checker.

Jacinto is Spanish-only. It checks Markdown and MDX, plain text, LaTeX, Typst,
and Org buffers through a local language server. Nothing leaves your machine.

## Requirements

- Neovim 0.11+ (0.10 works through a fallback, but is not supported).
- `jacinto-ls` on your `PATH`.

Build the server from this repository:

```sh
cargo build --release -p jacinto-ls
# then put target/release/jacinto-ls on your PATH
```

## Installation

With `lazy.nvim` (monorepo path):

```lua
{
  dir = "/path/to/jacinto/editors/nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

Once published as a standalone plugin:

```lua
{
  "xoconoch/jacinto.nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

## Native setup (no plugin)

If you only want the language server, Neovim 0.11+ can use the bundled
`lsp/jacinto.lua` config directly when the plugin directory is on `runtimepath`:

```lua
vim.lsp.config("jacinto", {
  cmd = { "jacinto-ls", "--stdio" },
  filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
  root_markers = { ".git" },
  settings = {
    jacinto = { diagnosticDelayMs = 400 },
  },
})
vim.lsp.enable("jacinto")
```

## Configuration

`.mdx` files are detected as `markdown.mdx` automatically. MDX imports, JSX
components, and `{expressions}` are skipped so only prose is checked.

```lua
require("jacinto").setup({
  cmd = { "/absolute/path/to/jacinto-ls", "--stdio" },
  filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
  settings = {
    jacinto = {
      diagnosticDelayMs = 400,
      maxSentenceWords = 60,
    },
  },
})
```

`maxSentenceWords` is the word count above which the `LongSentences` rule
warns. It defaults to 60. To disable that rule entirely, set
`linters = { LongSentences = false }`.

Diagnostics presentation is left to your own `vim.diagnostic.config`:

```lua
vim.diagnostic.config({
  virtual_text = true,
  update_in_insert = false,
  severity_sort = true,
})
```

## Commands

| Command | Description |
|---|---|
| `:JacintoFix` | Show quickfix suggestions at the cursor |
| `:JacintoNext` / `:JacintoPrev` | Jump between diagnostics |
| `:JacintoAddWord` | Add the word under the cursor to the user dictionary |
| `:JacintoIgnoreLint` | Ignore the diagnostic under the cursor |
| `:JacintoDiagnostics` | Put diagnostics in the quickfix list |
| `:JacintoInfo` | Show client information |
| `:checkhealth jacinto` | Check the server and client setup |

No default keymaps are set.
