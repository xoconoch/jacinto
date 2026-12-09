# Guía para agentes de Jacinto

Jacinto es un fork **solo para español y solo para Neovim** de Harper. Mantén
los cambios dentro de ese alcance.

## Lee primero

1. `AGENT_POLICY.md`
2. `README.md`
3. `ARCHITECTURE.md`
4. `editors/nvim/README.md`
5. `CONTRIBUTING.md`

## Mapa del repositorio

- `jacinto-core` — motor del corrector (lexing, documentos, ortografía, lints).
- `jacinto-ls` — servidor LSP por stdio que usa Neovim.
- `jacinto-cli` — CLI de desarrollo y depuración.
- `jacinto-dictionary-wordlist` — utilidades de carga y guardado del
  diccionario.
- `jacinto-typst`, `jacinto-tex` — analizadores de prosa.
- `jacinto-brill`, `jacinto-pos-utils` — primitivas POS.
- `editors/nvim` — plugin Lua `jacinto.nvim` y sus pruebas.
- `tools` — script de construcción del diccionario de español y suplemento.

No añadas objetivos de VS Code, navegador, wasm/npm, escritorio ni otros
editores.

## Comandos

La toolchain vive en el entorno de desarrollo de Nix (`flake.nix`):

```sh
nix develop
just --list
just check        # cargo check --workspace
just format       # cargo fmt --all
just lint         # clippy, avisos como errores
just build        # binarios de release jacinto-ls + jacinto-cli
just test-nvim    # prueba de humo de Neovim sin interfaz
just dictionary-es
```

Ejecuta `just format` antes de entregar trabajo. La suite completa de pruebas
de Rust está en verde.

## Estilo de Rust

- Mantén los elementos privados por defecto. Usa `pub` simple cuando un
  elemento deba ser visible fuera de su módulo; nunca `pub(crate)` ni
  `pub(super)`.
- Los linters se ejecutan en cada pulsación. Evita asignaciones innecesarias en
  rutas calientes.
- Prefiere los ayudantes sin asignación de `char_string.rs` y
  `token_string_ext.rs`.
- Mantén centralizada la construcción de diccionarios y linters en
  `jacinto-ls`.

## Reglas de español

- Nunca portes ni añadas reglas gramaticales de inglés.
- Coloca las reglas de español en la ruta de linting de español
  (`jacinto-core/src/linting/`).
- Incluye al menos 15 pruebas que cubran verdaderos positivos, falsos positivos
  y verdaderos negativos.
- Prefiere Weir para reglas simples de frase o estilo; usa Rust cuando se
  requiera morfología o contexto.
- Regenera el diccionario con `just dictionary-es` después de cambiar la
  fuente.
- Mantén los resultados conservadores: los falsos positivos son peores que los
  lints omitidos.
- Añade prosa limpia a `jacinto-core/tests/corpus/` al añadir reglas;
  `just test-corpus` debe seguir en verde.

## Plugin de Neovim

- `editors/nvim/lsp/jacinto.lua` es la configuración para 0.11+.
- `editors/nvim/lua/jacinto/init.lua` contiene `setup` y los comandos.
- Añade o actualiza la prueba sin interfaz en `editors/nvim/tests/` para los
  cambios de comportamiento.
- No añadas atajos de teclado por defecto; publica comandos y ejemplos
  documentados.
