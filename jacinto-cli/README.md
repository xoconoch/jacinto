# `jacinto-cli`

A developer/debug CLI for Jacinto.

It is used to inspect tokenization, dictionaries, and lint output while working
on the engine. It is not a supported end-user surface; Neovim is.

```sh
# Lint text
cargo run -p jacinto-cli -- lint "Voy a el mercado."

# Dump the curated dictionary
cargo run -p jacinto-cli -- words
```
