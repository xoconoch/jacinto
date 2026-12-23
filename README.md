# Jacinto

Jacinto es un corrector ortográfico y gramatical de español para Neovim. Es un
fork duro de [Harper](https://github.com/automattic/harper), recortado a un solo
idioma y a un solo editor.

Funciona completamente sin conexión. Nada de lo que escribes sale de tu máquina.

## Estado

Desarrollo activo. Versión actual: **2.7.1**. Funcionan el diccionario de
español, el tokenizador, la capa de morfología/POS, el LSP, el plugin de Neovim
y **103 reglas de español**. El motor incluye un silabificador y un motor de
acentuación, una tabla léxica de acentos generada, las reglas centrales de
tildes diacríticas, un bloque completo de concordancia, un bloque verbal que
cubre el modo subjuntivo, la prótasis condicional, las perífrasis, el mal uso
del gerundio, `ser/estar`, los clíticos, los imperativos, las formas irregulares
y el `haber` impersonal; además de un bloque de preposiciones y régimen,
reglas de homófonos, reglas de mayúsculas y ortografía para gentilicios,
estaciones, títulos, siglas, abreviaturas, unidades, prefijos y expresiones
fijas, reglas de estilo de puntuación para comillas anidadas, espaciado de
comillas angulares, rayas y listas complejas, comprobaciones de estilo y
anglicismos, y manejo de voseo/leísmo según el dialecto. El conjunto de reglas
de inglés se ha eliminado.

Los documentos Markdown, MDX, texto plano, LaTeX, Typst y Org se comprueban a
través del servidor local. En MDX se omiten las importaciones, los componentes
JSX y las expresiones `{...}` para revisar solo la prosa.

### Rendimiento

- El `initialize` del LSP responde en unos **1,5 ms**.
- Los primeros diagnósticos tras abrir un documento típico tardan unos
  **30 ms**.
- Los diagnósticos típicos de `didChange` tardan unos **2,5 ms**.
- `jacinto-cli lint` sobre un texto corto tarda unos **35 ms** en total.
- El diccionario curado se distribuye como blobs `bincode`/FST precompilados,
  así que carga en unos **26 ms** en lugar de analizar y expandir la lista de
  palabras en texto al arrancar.
- El LSP aplaza la construcción del diccionario y el linting hasta que se abre
  un documento, y reutiliza diccionarios, lints ignorados y linters entre
  ediciones.

## Requisitos

- Neovim 0.11+ (el plugin tiene una alternativa de mejor esfuerzo para 0.10).
- Una toolchain de Rust, o el entorno de desarrollo de Nix en `flake.nix`.

## Compilación

```sh
nix develop --command cargo build --release --bin jacinto-ls
```

Pon `target/release/jacinto-ls` en tu `PATH`.

## Configuración de Neovim

Con `lazy.nvim`:

```lua
{
  dir = "/path/to/jacinto/editors/nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

También puedes usar directamente la configuración incluida `lsp/jacinto.lua`
con Neovim 0.11+.

Comandos: `:JacintoFix`, `:JacintoNext`, `:JacintoPrev`, `:JacintoAddWord`,
`:JacintoIgnoreLint`, `:JacintoDiagnostics`, `:JacintoInfo`. `:JacintoLanguage`
está ausente a propósito (Jacinto es solo para español). Consulta
`editors/nvim/README.md` para los detalles y las opciones de configuración.

## Desarrollo

```sh
just check        # cargo check --workspace
just format       # cargo fmt --all
just lint         # clippy con los avisos como errores
just test-rust    # toda la suite de Rust
just test-nvim    # prueba de humo de Neovim sin interfaz
just build        # binarios de release
just dictionary-es # regenera el diccionario y los datos derivados
```

El entorno de Nix proporciona Rust y el resto de la toolchain:

```sh
nix develop
```

## Estructura del repositorio

Todo el código Rust vive en un único crate `jacinto` en la raíz:

- `src/` — motor: lexing, spans, ediciones, diccionarios, lints, parsers
  (`src/parsers/`), etiquetado POS y chunking (`src/pos/`) y carga/guardado de
  listas de palabras (`src/spell/`).
- `src/bin/jacinto-ls/` — servidor de lenguaje que consume Neovim.
- `src/bin/jacinto-cli/` — CLI de desarrollo y depuración.
- `data/` — diccionario curado, blobs precompilados, léxicos y modelos Brill
  (`data/brill/`).
- `tests/` — pruebas de integración, corpus y vectores.
- `examples/` — utilidades de construcción del diccionario y perfilado.
- `editors/nvim` — el plugin Lua `jacinto.nvim`.
- `tools` — script de construcción del diccionario y datos suplementarios.

### CLI de desarrollo

`jacinto-cli` sirve para inspeccionar la tokenización, los diccionarios y la
salida de lints mientras se trabaja en el motor. No es una superficie soportada
para usuarios finales; esa superficie es Neovim.

```sh
# Revisar un texto
cargo run --bin jacinto-cli -- lint "Voy a el mercado."

# Volcar el diccionario curado
cargo run --bin jacinto-cli -- words

# Analizar tokens, spans o sintaxis superficial
cargo run --bin jacinto-cli -- parse "Texto de ejemplo."
cargo run --bin jacinto-cli -- spans "Texto de ejemplo."
cargo run --bin jacinto-cli -- syntax "Texto de ejemplo."
```

`lint` acepta archivos o texto, lee de la entrada estándar si no se indica nada,
y permite filtrar reglas con `--only` / `--ignore`, elegir el dialecto con
`--dialect` y ajustar `--max-sentence-words`.

### Uso como biblioteca

```rust
use jacinto::linting::{LintGroup, Linter};
use jacinto::parsers::PlainEnglish;
use jacinto::spell::FstDictionary;
use jacinto::{Dialect, Document};

let text = "Voy a el mercado.";
let parser = PlainEnglish;

let document = Document::new(text, &parser, &FstDictionary::curated());

let dict = FstDictionary::curated();
let mut linter = LintGroup::new_curated(dict, Dialect::Spain);

for lint in linter.lint(&document) {
    println!("{:?}", lint);
}
```

## Datos del diccionario

La lista de palabras curada se genera a partir del proyecto de dominio público
[olea/lemarios](https://github.com/olea/lemarios). Consulta
`tools/build_spanish_dictionary.py`.

## Agradecimientos

Jacinto se apoya en Harper, de Automattic y sus colaboradores, usado bajo la
licencia Apache-2.0.
