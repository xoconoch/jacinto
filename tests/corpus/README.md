# Corpus de regresión de español

## Corpus dorado

`gold/` contiene prosa española limpia usada como puerta de falsos positivos con
cero lints.

- `manana.md`, `viaje.md`, `tecnologia.md`, `receta.md` son de escritura manual.
- `generado-*.md` es un corpus de regresión sintético y determinista que cubre
  prosa declarativa cotidiana y combinaciones habituales de
  sustantivo/verbo/adjetivo.
- La puerta exige al menos 10 000 palabras y cero lints. El corpus actual ronda
  las 10 300 palabras.

Las muestras escritas a mano son texto original creado para Jacinto y pueden
reutilizarse bajo la licencia Apache-2.0 del repositorio.

## Corpus de errores

`error/cases.tsv` contiene las columnas `rule`, `wrong` y `right`, y actualmente
tiene 98 casos curados. La prueba `error_corpus` exige que cada caso sea
detectado por la regla indicada y, cuando se proporciona una corrección, que la
corrección sea exacta y que la oración corregida no produzca ningún lint.

Juntas, ambas piezas forman la puerta de precisión/recall:

- corpus dorado: cero falsos positivos, mínimo de 10 000 palabras
- corpus de errores: todo error curado detectado, toda corrección exacta y toda
  oración corregida limpia
