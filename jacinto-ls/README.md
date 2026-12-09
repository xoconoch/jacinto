# `jacinto-ls`

El servidor de lenguaje de Jacinto. Habla LSP por stdio y lo consume el plugin
`jacinto.nvim`.

```sh
cargo build --release -p jacinto-ls
```

Ejecútalo con:

```sh
jacinto-ls --stdio
```

La configuración de Neovim vive en
[`editors/nvim`](../editors/nvim/README.md). El espacio de nombres de
configuración es `jacinto`.

El servidor publica diagnósticos y acciones rápidas para prosa española en
búferes Markdown y MDX, texto plano, LaTeX, Typst y Org.

Opciones principales: `maxSentenceWords`, `dialect`, `linters`,
`diagnosticSeverity`, las rutas de diccionarios e lints ignorados,
`maxFileLength`, `excludePatterns` y las opciones de Markdown y acciones de
código. `diagnosticDelayMs` se acepta por compatibilidad, pero no se aplica.
