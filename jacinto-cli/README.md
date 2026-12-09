# `jacinto-cli`

CLI de desarrollo y depuración para Jacinto.

Sirve para inspeccionar la tokenización, los diccionarios y la salida de lints
mientras se trabaja en el motor. No es una superficie soportada para usuarios
finales; esa superficie es Neovim.

```sh
# Revisar un texto
cargo run -p jacinto-cli -- lint "Voy a el mercado."

# Volcar el diccionario curado
cargo run -p jacinto-cli -- words

# Analizar tokens, spans o sintaxis superficial
cargo run -p jacinto-cli -- parse "Texto de ejemplo."
cargo run -p jacinto-cli -- spans "Texto de ejemplo."
cargo run -p jacinto-cli -- syntax "Texto de ejemplo."
```

`lint` acepta archivos o texto, lee de la entrada estándar si no se indica nada,
y permite filtrar reglas con `--only` / `--ignore`, elegir el dialecto con
`--dialect` y ajustar `--max-sentence-words`.
