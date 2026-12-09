# Política para agentes

Jacinto es un fork personal de Harper. Los cambios pueden escribirse con agentes
de IA. Revisa los cambios generados antes de publicarlos en cualquier sitio, y no
envíes parches escritos por agentes a Harper upstream sin leer antes el
`AGENT_POLICY.md` de upstream.

Las reglas importantes de este repositorio:

- Mantén el proyecto solo para español y con Neovim como prioridad.
- Ejecuta `just format` antes de entregar trabajo.
- Ejecuta `just check` y `just test-nvim` para cambios de código.
- Mantén el diccionario reproducible con `just dictionary-es`.
