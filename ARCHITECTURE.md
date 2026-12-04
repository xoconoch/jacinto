# Jacinto Architecture

Jacinto is a Spanish-only, Neovim-only fork of Harper. The engine is Rust; the
editor integration is Lua and the standard LSP protocol.

## Crates

- `jacinto-core` — the checker engine: tokenization, documents, spans, edits,
  dictionaries, spelling, and lint rules.
- `jacinto-ls` — the language server. Speaks stdio LSP and publishes diagnostics
  and code actions.
- `jacinto-cli` — a developer tool for inspecting tokens, dictionaries, and lints.
- `jacinto-dictionary-wordlist` — loads and saves user/workspace dictionaries.
- `jacinto-typst`, `jacinto-tex` — parsers for prose filetypes.
- `jacinto-pos-utils` — POS/chunking traits and legacy English models.
- `esmorph` (crates.io) — Spanish morphological analyzer and POS tagger used by
  `jacinto-core/src/pos.rs`; English Brill/Burn models are no longer used at
  runtime.

## Neovim integration

`editors/nvim` contains the `jacinto.nvim` plugin:

- `lsp/jacinto.lua` — Neovim 0.11+ LSP config, auto-discovered.
- `lua/jacinto/init.lua` — `setup()` and user commands.
- `lua/jacinto/health.lua` — `:checkhealth jacinto`.
- `tests/` — headless Neovim smoke test.

The server is started over stdio. It sends `textDocument/publishDiagnostics` and
serves `textDocument/codeAction` quick fixes plus dictionary/ignore commands.
There is no completion, hover, or formatting support.

## Dictionary pipeline

`tools/build_spanish_dictionary.py` downloads the public-domain `olea/lemarios`
lemma list and a Spanish frequency list, keeps every lemma plus the most frequent
surface forms, adds `tools/spanish_supplement.txt`, normalizes, deduplicates, and
writes `jacinto-core/dictionary.es.dict`. The frequency list is used at build time
only and is not shipped.

Spelling uses the curated dictionary plus a conservative Spanish plural fallback
(`-s`, `-es`, `-ces` → `-z`) so plurals of known lemmas are accepted without
expanding every form into the word list.

## Design constraints

- Spanish only; the English rule set and data have been removed.
- Neovim is the only supported surface.
- No telemetry and no network access at runtime.
- Diagnostics are configurable in the client, not forced by the server.
