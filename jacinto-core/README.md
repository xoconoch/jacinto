# `jacinto-core`

`jacinto-core` es el motor de corrección de español detrás de Jacinto, un fork
de Harper centrado en Neovim.

Proporciona tokenización, modelado de documentos, spans, ediciones,
diccionarios, corrección ortográfica y reglas de lint. Es solo para español.

## Ejemplo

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

## Características

- Parser de Markdown, MDX, texto plano, LaTeX, Typst y Org.
- Diccionario curado, capa de morfología/POS y plausibilidad léxica para
  reducir falsos positivos.
- 103 reglas de español agrupadas por concordancia, verbos, preposiciones,
  homófonos, puntuación, mayúsculas, ortografía, estilo y dialecto.
- Corpus de regresión con puertas de falsos positivos y de errores.
- `concurrent`: usa primitivas seguras entre hilos (`Arc` en lugar de `Rc`).
  Lo activa `jacinto-ls` porque el servidor es asíncrono.

## Paquetes relacionados

- `jacinto-ls` — el servidor de lenguaje.
- `jacinto-cli` — CLI de desarrollo y depuración.
