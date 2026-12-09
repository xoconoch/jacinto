# Contribuir a Jacinto

Jacinto es un fork personal de Harper, solo para español. Las contribuciones
deben mantener el proyecto centrado: revisión de prosa española en Neovim.

## Desarrollo

```sh
nix develop
just check
just format
just lint
just test-rust
just test-nvim
just test-corpus
```

## Reglas

- Las reglas de español pertenecen a la ruta de linting de español; no portes
  reglas de inglés.
- Añade pruebas para verdaderos positivos, falsos positivos y verdaderos
  negativos.
- Añade prosa limpia a `jacinto-core/tests/corpus/` al añadir reglas; la puerta
  del corpus debe seguir en verde.
- Prefiere Weir para reglas simples de frase o estilo, y Rust cuando se
  requiera morfología o contexto.
- Regenera el diccionario con `just dictionary-es` si cambias la fuente o el
  suplemento.

## Commits

Mantén los commits pequeños y centrados. Usa un prefijo de tipo convencional
cuando ayude: `feat:`, `fix:`, `refactor:`, `docs:`, `chore:`.
