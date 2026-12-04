# `jacinto-core`

`jacinto-core` is the fundamental engine behind [Jacinto](https://writewithjacinto.com), the private grammar checker.

`jacinto-core` is [available on `crates.io`](https://crates.io/crates/jacinto-core) to enable Rust engineers to integrate high-quality grammar checking directly into their apps and workflows.
Feel free to use `jacinto-core` in your projects.
If you run into problems with the code, open an issue or, even better, create a pull request.
We are also happy to chat with you on [Discord](https://discord.com/invite/JBqcAaKrzQ).

[The documentation for `jacinto-core` is available online.](https://docs.rs/jacinto-core/latest/jacinto_core/)

If you would prefer to run Jacinto from inside a JavaScript runtime, [we have a package for that as well.](https://www.npmjs.com/package/jacinto.js)

## Example

Here's what a full end-to-end linting pipeline could look like using `jacinto-core`.

```rust
use jacinto_core::linting::{LintGroup, Linter};
use jacinto_core::parsers::PlainEnglish;
use jacinto_core::spell::FstDictionary;
use jacinto_core::{Dialect, Document};

let text = "This is an test.";
let parser = PlainEnglish;

let document = Document::new_curated(text, &parser);

let dict = FstDictionary::curated();
let mut linter = LintGroup::new_curated(dict, Dialect::American);

let lints = linter.lint(&document);

for lint in lints {
    println!("{:?}", lint);
}
```

## Features

`concurrent`: Whether to use thread-safe primitives (`Arc` vs `Rc`). Disabled by default.
It is not recommended unless you need thread safety (i.e. you want to use something like `tokio`).

## Other Relevant Packages

- [`jacinto-ls`](https://crates.io/crates/jacinto-ls)
- [`jacinto-tree-sitter`](https://crates.io/crates/jacinto-tree-sitter)
