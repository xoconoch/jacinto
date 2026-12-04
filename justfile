default:
    @just --list

# Format all Rust code.
format:
    cargo fmt --all

# Type-check the workspace.
check:
    cargo check --workspace

# Run clippy with warnings denied.
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Build the language server and the development CLI.
build:
    cargo build --release -p jacinto-ls -p jacinto-cli

# Rebuild the curated dictionary, accent lexicon, and verb maps.
dictionary-es:
    python3 tools/build_spanish_dictionary.py
    python3 tools/build_spanish_accent_lexicon.py
    python3 tools/build_spanish_verb_maps.py
    cargo run --release -p jacinto-core --example write_dict_blob
    cargo run --release -p jacinto-core --example write_fst_blob

# Run the headless Neovim smoke test against a locally built jacinto-ls.
test-nvim:
    cargo build -p jacinto-ls
    JACINTO_LS={{justfile_directory()}}/target/debug/jacinto-ls nvim --headless -u editors/nvim/tests/minimal_init.lua -l editors/nvim/tests/smoke.lua

# Run the Rust test suite.
test-rust:
    cargo test --workspace

# Run the clean-prose false-positive gate.
test-corpus:
    cargo test -p jacinto-core --test corpus
    cargo test -p jacinto-core --test error_corpus
