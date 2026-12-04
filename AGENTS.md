# Jacinto Agent Guide

Jacinto is a **Spanish-only, Neovim-only** fork of Harper. Keep changes inside
that scope.

## Read first

1. `AGENT_POLICY.md`
2. `README.md`
3. `ARCHITECTURE.md`
4. `editors/nvim/README.md`
5. `CONTRIBUTING.md`

## Repository map

- `jacinto-core` — checker engine (lexing, documents, spelling, lints).
- `jacinto-ls` — stdio LSP server used by Neovim.
- `jacinto-cli` — developer/debug CLI.
- `jacinto-dictionary-wordlist` — dictionary load/save helpers.
- `jacinto-typst`, `jacinto-tex` — prose parsers.
- `jacinto-brill`, `jacinto-pos-utils` — POS primitives.
- `editors/nvim` — `jacinto.nvim` Lua plugin and tests.
- `tools` — Spanish dictionary build script and supplement.

Do not add VS Code, browser, wasm/npm, desktop, or other editor targets.

## Commands

The toolchain lives in the Nix dev shell (`flake.nix`):

```sh
nix develop
just --list
just check        # cargo check --workspace
just format       # cargo fmt --all
just lint         # clippy, warnings denied
just build        # release jacinto-ls + jacinto-cli
just test-nvim    # headless Neovim smoke test
just dictionary-es
```

Run `just format` before handing work back. The full Rust test suite is green.

## Rust style

- Keep items private by default. Use plain `pub` when an item must be visible
  outside its module; never `pub(crate)` or `pub(super)`.
- Linters run on every keystroke. Avoid unnecessary allocations in hot paths.
- Prefer the zero-allocation helpers in `char_string.rs` and `token_string_ext.rs`.
- Keep dictionary/linter construction centralized in `jacinto-ls`.

## Spanish rules

- Never port or add English grammar rules.
- Put Spanish rules in the Spanish linting path (`jacinto-core/src/linting/`).
- Include at least 15 tests covering true positives, false positives, and true
  negatives.
- Prefer Weir for simple phrase/style rules; use Rust when morphology or context
  is required.
- Regenerate the dictionary with `just dictionary-es` after source changes.
- Keep results conservative: false positives are worse than missed lints.
- Add clean prose to `jacinto-core/tests/corpus/` when adding rules; `just test-corpus` must stay green.

## Neovim plugin

- `editors/nvim/lsp/jacinto.lua` is the 0.11+ config.
- `editors/nvim/lua/jacinto/init.lua` owns setup and commands.
- Add or update the headless test in `editors/nvim/tests/` for behavior changes.
- Do not add default keymaps; ship commands and documented examples.
