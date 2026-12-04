# Agent Policy

Jacinto is a personal fork of Harper. Changes may be authored with AI agents.
Review generated changes before pushing them anywhere public, and do not send
agent-authored patches to upstream Harper without reading upstream's
`AGENT_POLICY.md` first.

The important rules for this repository:

- Keep the project Spanish-only and Neovim-first.
- Run `just format` before handing work back.
- Run `just check` and `just test-nvim` for code changes.
- Keep the dictionary reproducible with `just dictionary-es`.
