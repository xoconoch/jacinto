# Jacinto

Jacinto is a Spanish grammar and spelling checker for Neovim. It is a hard fork
of [Harper](https://github.com/automattic/harper), trimmed to a single language
and a single editor.

It runs entirely offline. Nothing you write leaves your machine.

## Status

Early development. The Spanish dictionary, tokenizer, morphology/POS layer, LSP,
Neovim plugin, and 101 Spanish rules work. The engine includes a syllabifier and
stress engine, a generated lexical accent table, the core diacritic rules, a
full agreement block, a verb block covering subjunctive mood, conditional
protasis, periphrasis, gerund misuse, `ser/estar`, clitics, imperatives,
irregular forms, and impersonal `haber`, plus a preposition/régime block,
homophone rules, capitalization and orthography rules for demonyms, seasons,
titles, acronyms, abbreviations, units, prefixes, and fixed expressions, punctuation-style rules
for nested quotes, angle-quote spacing, dashes, and complex lists, style and
anglicism checks, and dialect-aware voseo/leísmo handling. The English rule set
has been removed.

### Performance

- LSP `initialize` responds in about **1.5 ms**.
- First diagnostics after opening a typical document: about **30 ms**.
- Typical `didChange` diagnostics: about **2.5 ms**.
- `jacinto-cli lint` on a short text: about **35 ms** total.
- The curated dictionary is shipped as precompiled `bincode`/FST blobs, so it
  loads in about **26 ms** instead of parsing and expanding the text word list
  at startup.
- The LSP defers dictionary construction and linting until a document is opened,
  and reuses dictionaries, ignored lints, and linters across edits.

## Requirements

- Neovim 0.11+ (the plugin has a best-effort 0.10 fallback).
- A Rust toolchain, or the Nix dev shell in `flake.nix`.

## Build

```sh
nix develop --command cargo build --release -p jacinto-ls
```

Put `target/release/jacinto-ls` on your `PATH`.

## Neovim setup

With `lazy.nvim`:

```lua
{
  dir = "/path/to/jacinto/editors/nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

Or use the bundled `lsp/jacinto.lua` config directly with Neovim 0.11+.

Commands: `:JacintoFix`, `:JacintoNext`, `:JacintoPrev`, `:JacintoAddWord`,
`:JacintoDiagnostics`, `:JacintoInfo`, `:JacintoLanguage` is intentionally absent
(Jacinto is Spanish-only). See `editors/nvim/README.md` for details.

## Development

```sh
just check        # cargo check --workspace
just format       # cargo fmt --all
just test-nvim    # headless Neovim smoke test
just build        # release binaries
just dictionary-es # regenerate the dictionary and derived accent lexicon
```

The Nix shell provides Rust and the rest of the toolchain:

```sh
nix develop
```

## Workspace

- `jacinto-core` — engine: lexing, spans, edits, dictionaries, lints.
- `jacinto-ls` — language server consumed by Neovim.
- `jacinto-cli` — developer/debug CLI.
- `jacinto-dictionary-wordlist` — dictionary load/save helpers.
- `jacinto-typst`, `jacinto-tex` — prose parsers.
- `jacinto-brill`, `jacinto-pos-utils` — POS tagging primitives.
- `editors/nvim` — the `jacinto.nvim` Lua plugin.
- `tools` — dictionary build and supplement data.

## Dictionary data

The curated word list is generated from the public-domain
[olea/lemarios](https://github.com/olea/lemarios) project. See
`tools/build_spanish_dictionary.py`.

## Acknowledgements

Jacinto builds on Harper by Automattic and contributors, used under the
Apache-2.0 license.
