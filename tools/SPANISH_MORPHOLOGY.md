# Datos de morfología del español

`spanish_morphology.txt` está curado a mano.

`spanish_nominals.tsv` se deriva del extracto del Wikcionario en español
publicado por [kaikki.org](https://kaikki.org/dictionary/Spanish/), disponible
bajo **CC BY-SA 4.0** (y GFDL). Aquí solo se guardan hechos gramaticales
derivados (forma superficial, lema, categoría gramatical, género y número). El
archivo se usa en tiempo de construcción para emitir los flags de Rune en
`jacinto-core/dictionary.es.dict`.

Los datos derivados siguen bajo CC BY-SA 4.0 y se mantienen separados del código
fuente Apache-2.0. Revisa la licencia antes de distribuir binarios que incorporen
el diccionario generado.

Regenera el diccionario con `just dictionary-es`, que también reconstruye el
léxico de acentos y los mapas verbales.
