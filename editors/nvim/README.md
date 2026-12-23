# jacinto.nvim

Integración de Neovim para [Jacinto](https://github.com/xoconoch/jacinto), un
corrector ortográfico y gramatical de español.

Jacinto es solo para español. Revisa búferes Markdown y MDX, texto plano, LaTeX,
Typst y Org a través de un servidor de lenguaje local. Nada sale de tu máquina.

## Requisitos

- Neovim 0.11+ (0.10 funciona con una alternativa, pero no está soportado).
- `jacinto-ls` en tu `PATH`.

Compila el servidor desde este repositorio:

```sh
cargo build --release --bin jacinto-ls
# después pon target/release/jacinto-ls en tu PATH
```

## Instalación

Con `lazy.nvim` (ruta del monorepo):

```lua
{
  dir = "/path/to/jacinto/editors/nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

Cuando se publique como plugin independiente:

```lua
{
  "xoconoch/jacinto.nvim",
  config = function()
    require("jacinto").setup()
  end,
}
```

## Configuración nativa (sin plugin)

Si solo quieres el servidor de lenguaje, Neovim 0.11+ puede usar directamente
la configuración incluida `lsp/jacinto.lua` cuando el directorio del plugin está
en `runtimepath`:

```lua
vim.lsp.config("jacinto", {
  cmd = { "jacinto-ls", "--stdio" },
  filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
  root_markers = { ".git" },
  settings = {
    jacinto = { diagnosticDelayMs = 400 },
  },
})
vim.lsp.enable("jacinto")
```

## Configuración

Los archivos `.mdx` se detectan como `markdown.mdx` automáticamente. Las
importaciones MDX, los componentes JSX y las expresiones `{...}` se omiten para
revisar solo la prosa.

```lua
require("jacinto").setup({
  cmd = { "/absolute/path/to/jacinto-ls", "--stdio" },
  filetypes = { "markdown", "markdown.mdx", "mdx", "text", "tex", "typst", "org" },
  settings = {
    jacinto = {
      diagnosticDelayMs = 400,
      maxSentenceWords = 60,
      dialect = "Spain", -- "Spain" | "Mexico" | "Argentina"
    },
  },
})
```

`maxSentenceWords` es el número de palabras a partir del cual avisa la regla
`LongSentences`. Por defecto es 60. Para desactivar esa regla por completo,
usa `linters = { LongSentences = false }`.

`diagnosticDelayMs` se conserva por compatibilidad con la configuración del
plugin, pero el servidor actual no aplica un retraso configurable.

Otras opciones del servidor:

| Opción | Descripción |
|---|---|
| `linters` | Activa o desactiva reglas por nombre: `{ SpanishVoseo = false }` |
| `diagnosticSeverity` | `"error"`, `"warning"`, `"information"` o `"hint"` |
| `userDictPath` | Diccionario personal del usuario |
| `fileDictPath` | Directorio de diccionarios por archivo |
| `workspaceDictPath` | Diccionario del espacio de trabajo (por defecto `.jacinto-dictionary.txt`) |
| `ignoredLintsPath` | Directorio de lints ignorados |
| `maxFileLength` | Tamaño máximo del archivo antes de omitirlo (120 000 bytes) |
| `excludePatterns` | Lista de patrones glob que no se deben revisar |
| `markdown.IgnoreLinkTitle` | Ignora el título de los enlaces Markdown |
| `codeActions.ForceStable` | Coloca las acciones inestables al final |

La presentación de los diagnósticos queda a cargo de tu propio
`vim.diagnostic.config`:

```lua
vim.diagnostic.config({
  virtual_text = true,
  update_in_insert = false,
  severity_sort = true,
})
```

## Comandos

| Comando | Descripción |
|---|---|
| `:JacintoFix` | Muestra las sugerencias rápidas en el cursor |
| `:JacintoNext` / `:JacintoPrev` | Salta entre diagnósticos |
| `:JacintoAddWord` | Añade la palabra bajo el cursor al diccionario de usuario |
| `:JacintoIgnoreLint` | Ignora el diagnóstico bajo el cursor |
| `:JacintoDiagnostics` | Coloca los diagnósticos en la lista de quickfix |
| `:JacintoInfo` | Muestra información del cliente |
| `:checkhealth jacinto` | Comprueba la configuración del servidor y del cliente |

No se define ningún atajo de teclado por defecto.
