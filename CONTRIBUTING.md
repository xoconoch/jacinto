# Contributing to Jacinto

Jacinto is a personal, Spanish-only fork of Harper. Contributions should keep the
project focused: Spanish prose checking in Neovim.

## Development

```sh
nix develop
just check
just format
just test-nvim
```



## Rules

- Spanish rules belong in the Spanish linting path; do not port English rules.
- Add tests for true positives, false positives, and true negatives.
- Add clean prose to `jacinto-core/tests/corpus/` when adding rules; the corpus gate must stay green.
- Prefer Weir for simple phrase/style rules and Rust when morphology or context
  is required.
- Regenerate the dictionary with `just dictionary-es` if you change the source or
  supplement.

## Commits

Keep commits small and focused. Prefix with a conventional type where it helps:
`feat:`, `fix:`, `refactor:`, `docs:`, `chore:`.
