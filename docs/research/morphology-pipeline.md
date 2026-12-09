# Canalización de morfología del español — informe de investigación

**Conclusión:** ninguna fuente ofrece género y TAM verbal completos del español
con una licencia permisiva. RLA-ES solo cubre ortografía; Wiktionary/kaikki es
la fuente práctica para género de sustantivos/adjetivos y persona/número/tiempo/
modo de verbos; UD sirve de validación. Recomendación: kaikki → TSV filtrado por
frecuencia → flags de Rune conservadores, con revisión legal de CC BY-SA.

## Licencia / cobertura / conversión

| Fuente | Licencia | Cobertura | Conversión |
|---|---|---|---|
| **RLA-ES** `es_ES` — https://github.com/sbosio/rla-es | MPL-1.1 **o** GPL-3+ **o** LGPL-3+ | 71 934 raíces; `unmunch` da 865 313 formas únicas; 6 690 reglas de afijos | Solo ortografía. `.dic`/`.aff` no tienen **campos morfológicos**; `G` deriva femenino, `S` plural, `R/E/I/X/D` formas verbales, pero no etiquetas POS/género/TAM. |
| **morph-fst** — https://github.com/CoderDayton/morph-fst | Código Apache-2.0; `data/spanish.morph` MPL-1.1 | 36 280 lemas, 1 041 540 formas | `V;IND;PRS;1;SG`, `N;SG`, `ADJ;SG` al estilo UD; **sin género de sustantivos/adjetivos**. |
| **Wiktionary/kaikki** — https://kaikki.org/dictionary/Spanish/kaikki.org-dictionary-Spanish.jsonl.gz | CC BY-SA 4.0 + GFDL | 775 464 palabras, 879 175 acepciones; 8 850 tablas verbales; 92 024 lemas nominales con género; 75 038 lemas adjetivales | Directo: `pos`, `head_templates` (`m`/`f`), etiquetas de `forms[]`, `senses[]`. JSONL de 1,0 GB; 102,5 MB gzip. |
| **UD AnCora** — https://github.com/UniversalDependencies/UD_Spanish-AnCora | CC BY 4.0 según `LICENSE.txt`; el README dice GNU heredado — contradictorio | 547 558 tokens, 38 806 formas, 25 959 lemas; 2 235 lemas verbales | Rasgos oro; solo ocurrencias del corpus, no paradigmas. Validar/desambiguar. |
| **UD GSD** — https://github.com/UniversalDependencies/UD_Spanish-GSD | CC BY-SA 4.0 | 423 258 tokens, 45 480 formas, 34 111 lemas | Etiquetado automáticamente; menor autoridad. |
| **olea/lemarios** — https://github.com/olea/lemarios | Dedicación al dominio público | 10 783 lemas verbales, 543 570 formas; sin rasgos | Respaldo superficial. Las conjugaciones se extrajeron de páginas de la RAE; la procedencia debe revisarse. |
| **esMorph** — https://github.com/SergeyShk/esMorph | Código MIT; diccionario CC BY-SA 4.0 | Wheel de 5,3 MB; análisis/formas completos | Conversor sencillo, pero sobregenera formas arcaicas (`fablar`, `fablava`); filtra. |
| **doozan/spanish_data** — https://github.com/doozan/spanish_data | Repo CC-BY-4.0; `frequency.csv` dice CC-BY-SA 3.0 | 25 018 lemas, 159 351 superficies con POS | Solo ranking; el 88,7 % de las superficies están en kaikki (verbos 91,2 %, sustantivos 99,2 %, adjetivos 99,6 %). |
| **Fred Jehle** — https://github.com/ghidinelli/fred-jehle-spanish-verbs | CC BY-NC-SA 3.0 | 600 verbos, 11k formas | **Rechazar** (No comercial). |
| **SVMorph** — https://github.com/CoDaS-Lab/SVMorph | Sin licencia | ~1 000 verbos | **Rechazar** hasta que tenga licencia. |

Frecuencia: el `es_50k.txt` de `hermitdave/FrequencyWords` es código MIT /
contenido CC BY-SA 4.0; úsalo en tiempo de construcción. `doozan` añade rangos
de lema, pero es otra fuente CC-BY-SA. Evita SUBTLEX-ESP
(investigación/no comercial).

## Hallazgos

- **RLA-ES no puede responder “¿`libro` es masculino?” ni “¿`hablaba` es 1.ª o
  3.ª persona?”** `unmunch` solo da grafías. `morph-fst` recupera TAM verbal y
  plural, pero pierde el género léxico.
- **kaikki tiene lo necesario**: `forms` verbales como
  `{"form":"hablo","tags":["first-person","indicative","present","singular"]}`;
  sustantivos con `head_templates:[{"name":"es-noun","args":{"1":"m"}}]` y
  formas de plural. Advertencias: registros form-of, formas obsoletas o
  dialectales, `padre`→`madre` como otro lema, clíticos y sustantivos `el/la`.
- **UD AnCora valida bien.** En el dev de AnCora, la muestra de los 1 000 verbos
  principales coincide con el **99,95 %** de los conjuntos de rasgos finitos en
  los tokens cubiertos; la muestra de los 5 000 nominales principales coincide
  con el **99,96 %** de género/número (adjetivos de género común como comodín).
  Cobertura: 94,5 % de los tokens verbales finitos de AnCora y 81,6 % de los
  tokens nominales.

## Canalización recomendada

1. Guarda en caché `kaikki.org-dictionary-Spanish.jsonl.gz` (102,5 MB) con un
   SHA-256 fijado; procésalo en streaming y nunca confirmes el volcado.
2. Filtra:
   - Sustantivos: exactamente un género; lema + formas de `plural`; descarta
     contrapartes `feminine` y nombres propios; deja sin anotar los sustantivos
     ambiguos `el/la` (`frente`, `capital`, `orden`, `cura`).
   - Adjetivos: cuatro formas → M/F × S/P; invariable (`feliz`, `libre`) → sin
     género, S/P.
   - Verbos: conserva `source=conjugation`; descarta `obsolete`, `archaic`,
     `dialectal`, `alternative`, `combined-form`, `table-tags`, `negative`,
     `vos-form`, `voseo`; descarta formas con varias palabras o con clíticos.
     Conserva infinitivo, gerundio, participio pasado, indicativo/subjuntivo/
     imperativo/condicional finitos.
3. Ordena con `es_50k` sumando los recuentos de formas de cada lema. Incluye
   todos los lemas y todas las formas de los ~1 000–1 500 verbos principales y
   de los ~5 000–8 000 nominales principales; los paradigmas completos (~1M de
   formas) son demasiado grandes.
4. Escribe `tools/spanish_morphology.tsv` (gzip, solo hechos derivados):
   `surface  lemma  pos  gender  number  verb_form  mood  tense  person  lemma_rank  lemma_freq  source`
5. En `build_spanish_dictionary.py`: lee el TSV, fusiona superficies duplicadas
   de forma conservadora (intersección de género/número/modo/tiempo/persona),
   deja que las anulaciones de `spanish_morphology.txt` ganen y emite
   `word/FLAGS`.
6. Añade `SpanishVerbData { mood, tense, person, number, non_finite }` bajo
   `VerbData.spanish`; añade `Mood`, `Tense`, `NonFiniteVerbForm`; fusiona en
   `VerbData::or`; amplía `annotations.es.json` y la comprobación de flags
   permitidos.
7. Añade 15+ pruebas de metadatos, validación con AnCora y `just test-corpus`.

### Flags de Rune

| Flag | Significado | Flag | Significado |
|---|---|---|---|
| `V` | verbo | `n/g/d` | infinitivo/gerundio/participio pasado |
| `i/u/m/c` | indicativo/subjuntivo/imperativo/condicional | `e/t/f/w` | presente/pretérito/imperfecto/futuro |
| `1/2/3` | persona | `S/P` | singular/plural (nivel superior + verbo) |

`annotations.es.json`:
```json
"V": {"metadata": {"verb": {}}},
"i": {"metadata": {"verb": {"spanish": {"mood": "Indicative"}}}},
"S": {"metadata": {"grammatical_number": "Singular",
                    "verb": {"spanish": {"number": "Singular"}}}}
```

**Límite:** una entrada de Rune guarda un solo valor por campo. Las formas
sincréticas (`hablaba` 1/3 sg; `casas` sustantivo pl frente a verbo 2 sg) no
pueden llevar ambas lecturas; emite solo los rasgos compartidos
(`hablaba/VifS`, `casas/Vie2FN`). Para análisis exactos, conserva el TSV
sidecar o convierte `VerbData.spanish` en `SmallVec<[SpanishVerbData; 2]>`.

### Filas de ejemplo

```text
hablar  hablar  verb  -  -  Inf  -  -  -  16  1051556  kaikki
hablo   hablar  verb  -  S  Fin  Ind  Pres  1  16  1051556  kaikki
hablaba hablar  verb  -  S  Fin  Ind  Imp   1  16  1051556  kaikki
hablado hablar  verb  M  S  Part  -  Past  -  16  1051556  kaikki
libro   libro   noun  M  S  -  -  -  -  128  143250  kaikki
libros  libro   noun  M  P  -  -  -  -  128  143250  kaikki
bueno   bueno   adj   M  S  -  -  -  -  55  259609  kaikki
feliz   feliz   adj   -  S  -  -  -  -  110  159733  kaikki
```

Rune: `hablar/Vn`, `hablo/Vie1S`, `hablaba/VifS`, `hablado/VdSM`, `libro/MSN`,
`libros/MPN`, `bueno/MSA`, `feliz/SA`.

Muestras: `sample_verbs_top1000.tsv` (999 lemas, 66 266 filas),
`sample_nominals_top5000.tsv` (3 371 sustantivos + 1 359 adjetivos, 11 342
filas), `sample_rune.dict` (64 896 superficies),
`annotations.es.proposed.json`, `tsv_to_rune.py`, `build_samples.py`.

## Revisión legal necesaria

- **CC BY-SA:** el TSV/diccionario derivado es una base de datos derivada;
  mantenlo bajo CC BY-SA 4.0 con avisos; no lo relicencies como Apache-2.0.
  Confirma código Apache + datos CC BY-SA.
- **MPL-1.1:** los datos de RLA-ES/morph-fst tienen obligaciones de copyleft y
  aviso a nivel de archivo; la compatibilidad con Apache-2.0 necesita asesoría
  legal.
- **AnCora:** `LICENSE.txt` dice CC BY 4.0; el README dice GNU heredado.
  Resuélvelo antes de usarlo.
- **olea:** la dedicación al dominio público puede no aclarar las conjugaciones
  extraídas de la RAE.
- **Selección por frecuencia:** los recuentos CC BY-SA pueden hacer que la
  selección sea derivada.
- **Nombres propios / derechos de bases de datos de la UE:** filtra nombres;
  confirma los derechos sui generis.

## Estado de implementación

La canalización ya está integrada de forma parcial: `tools/spanish_nominals.tsv`
contiene los hechos derivados de kaikki y `just dictionary-es` reconstruye el
diccionario, el léxico de acentos y los mapas verbales. El análisis esMorph se
usa en tiempo de ejecución para POS y morfología en `jacinto-core/src/pos.rs`.
