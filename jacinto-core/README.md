# `jacinto-core`

`jacinto-core` is the Spanish checker engine behind Jacinto, a Neovim-focused
fork of Harper.

It provides tokenization, document modeling, spans, edits, dictionaries,
spellchecking, and lint rules. It is Spanish-only.

## Example

```rust
use jacinto_core::linting::{LintGroup, Linter};
use jacinto_core::parsers::PlainEnglish;
use jacinto_core::spell::FstDictionary;
use jacinto_core::{Dialect, Document};

let text = "Voy a el mercado.";
let parser = PlainEnglish;

let document = Document::new(text, &parser, &FstDictionary::curated());

let dict = FstDictionary::curated();
let mut linter = LintGroup::new_curated(dict, Dialect::Spain);

for lint in linter.lint(&document) {
    println!("{:?}", lint);
}
```

## Features

`concurrent`: use thread-safe primitives (`Arc` instead of `Rc`). Enabled by
`jacinto-ls` because the server is async.

## Related packages

- `jacinto-ls` — the language server.
- `jacinto-cli` — a developer/debug CLI.
