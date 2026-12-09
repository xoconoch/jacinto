# Estrategia de corpus de control de calidad del español para Jacinto

**Estado actual:** la puerta limpia tiene 14 documentos (4 escritos a mano y 10
generados), unas 10 300 palabras y `MAX_LINTS = 0`. El registro contiene **103
reglas de español** registradas en `LintGroup`. Un falso positivo a este tamaño
es aproximadamente **0,1 por 1000 palabras**, así que la puerta ya detecta
regresiones y empieza a medir precisión. `Dialect` ya tiene `Spain`, `Mexico` y
`Argentina`; el dialecto cambia el diccionario y las reglas sensibles (voseo,
leísmo y variantes léxicas). El corpus de errores vive en
`jacinto-core/tests/corpus/error/cases.tsv` con 98 casos curados.

## 1. Fuentes que permiten redistribución

| Fuente | Género / dialecto | Licencia | Condiciones |
|---|---|---|---|
| [Gutenberg ES](https://www.gutenberg.org/browse/languages/es), [Wikisource](https://es.wikisource.org/) | Literatura; ES/MX/AR | Dominio público (revisar plazo); las contribuciones de Wikisource son CC BY-SA 4.0 | Cita autor/obra/URL; elimina la marca de Gutenberg |
| [BOE](https://www.boe.es/buscar/act.php?id=BOE-A-1978-31229) | Administración; ES | Condiciones de reutilización (comercial/no comercial) | “Fuente: Agencia Estatal BOE”; indica que el texto consolidado es informativo; incluye la fecha de actualización; no reclames oficialidad |
| [DOF / Diputados](https://www.diputados.gob.mx/LeyesBiblio/pdf/CPEUM.pdf) | Administración; MX | Los textos oficiales no están protegidos, LFDA art. 14.8 | Cita el DOF; respeta el texto oficial |
| [Argentina.gob.ar](https://www.argentina.gob.ar/acerca) | Administración/noticias; AR | CC BY 4.0 | Atribución, enlace e indicación de cambios |
| [EUR-Lex](https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=es) | Administración/técnico; UE | CC BY 4.0 | Atribución a la UE, enlace y cambios |
| [SINC](https://www.agenciasinc.es/Sobre-SINC/Licencia-CC) | Noticias de ciencia; ES | CC BY 4.0 (excluye contenido de EFE) | Cita SINC + autor y enlace |
| [Global Voices ES](https://es.globalvoices.org/) | Noticias; LatAm | CC BY 3.0 | Autor + enlace original al inicio; cambios |
| [Wikinoticias](https://es.wikinews.org/) | Noticias; LatAm/ES | CC BY 4.0 desde el 25-09-2005; anteriores 2.5 | Enlace y cambios; calidad variable |
| [Wikipedia ES](https://es.wikipedia.org/) | Enciclopédico; todos | CC BY-SA 4.0 | Enlace, cambios, compartir igual; aislar en `third-party/` |

La prosa española realmente CC0 es escasa; el dominio público es el equivalente
práctico. **Evita:** The Conversation (CC BY-ND), BVMC (derechos de edición
reservados), `eldiario.es` (CC BY-NC), RAE/Fundéu. Hay muestras cortas
atribuidas en `samples.md`.

**Descarga/normalización:** fija URL + revisión/oldid + fecha + SHA-256 en
`sources.toml`; toma extractos de 200–400 palabras, nunca obras completas. Usa
`action=raw` (Wikisource), `prop=extracts&explaintext=1` (Wikipedia), `?tn=1`/PDF
(BOE, DOF). Elimina navegación, referencias, pies de foto, plantillas, `cita
requerida` y espacios de ancho cero. UTF-8 NFC, LF, espacios simples; conserva
`«»`, `¿¡` y las tildes. Corrige las erratas reales a mano y registra las
ediciones. La CI nunca descarga.

## 2. Estructura

```text
tests/corpus/
  README.md  ATTRIBUTION.md  sources.toml
  gold/                     # 1–2k palabras, revisadas a mano, cero lints
  clean/es-ES|es-MX|es-AR/{literature,government,news,encyclopedic,technical}/
  errors/{grammar,orthography,punctuation,dialect-negatives}.jsonl
  third-party/              # Wikipedia/SA, aviso separado
```

Nombres de archivo `source-slug-year.md`; el dialecto y el género se deducen de
la ruta, de modo que el arnés recorre el árbol en lugar de codificar archivos a
mano. Objetivo: 8–10k palabras por dialecto (30k en total, ~250 KB), luego
40–50k. Un extracto por fuente, de 200–400 palabras, con un máximo de 500.

## 3. Corpus de errores y arnés de CI

El corpus actual usa `error/cases.tsv` con tres columnas: `rule`, `wrong` y
`right`. Cada fila debe ser detectada por la regla indicada, la corrección debe
coincidir exactamente y la oración corregida debe producir cero lints.

El formato JSONL propuesto para ampliar el corpus es un objeto por línea:

```json
{"id":"es-grammar-dequeismo-001","dialect":"es-ES","genre":"grammar","category":"Grammar","rule":"SpanishDequeismo","input":"Creo de que vendrá.","output":"Creo que vendrá.","expect_lints":1}
{"id":"es-AR-voseo-001","dialect":"es-AR","genre":"dialect","category":"Regionalism","rule":null,"input":"Vos tenés razón y podés venir cuando quieras.","expect_lints":0}
```

`category` se deserializa en `LintKind`. `rule` es el nombre registrado del
linter; el arnés actual ya compara por regla y por corrección exacta.

Arnés (prueba de integración de Rust, sin conexión):
1. Recorrer `gold/**/*.md`; contar palabras y ejecutar
   `LintGroup::new_curated`.
2. `gold/`: cero lints en `Agreement`, `Grammar`, `WordChoice` y `Spelling`.
3. `clean/`: calcular `lints / words * 1000` y comparar con los presupuestos por
   género.
4. `errors/*.jsonl`: comprobar `lint_kind == category`; aplicar la sugerencia
   esperada; verificar la salida exacta; los lints extra son falsos positivos.
5. Métricas: recall = corregidos/total; precisión de corrección = salidas
   exactas/casos; falsos positivos limpios = lints/1000 palabras; precisión de
   errores = esperados/emitidos.
6. Puertas: recall ≥95 % global, ≥90 % por regla (≥20 casos/regla); precisión de
   corrección ≥98 %; falsos positivos limpios ≤1,0/1000; cero falsos positivos
   gramaticales/ortográficos en `gold/`; lints extra ≤2 %.
7. `baseline.json`; fallar con una regresión relativa >5 %; actualizar solo con
   `UPDATE_CORPUS_BASELINE=1`. `just test-corpus` (<2 s); ejecuciones mayores por
   la noche.

## 4. Presupuestos y crecimiento

| Género | Palabras | Gramática/ortografía | Estilo | Total |
|---|---:|---:|---:|---:|
| Administración/legal | 8k | 0 | 0,2/1000 | 0,2 |
| Noticias/ensayo | 10k | 0 | 0,5/1000 | 0,5 |
| Literatura | 8k | 0 | 1,0/1000 | 1,0 |
| Enciclopédico | 8k | 0,5/1000 (nombres) | 1,0/1000 | 1,5 |
| Técnico | 8k | 0 | 0,5/1000 | 0,5 |

Límite global **1,0/1000**, fallo duro 1,5. Con 40k palabras son 40 lints; cero
falsos positivos en 10k palabras solo demuestra ≲0,3/1000 (regla de tres), así
que 30–50k es el mínimo. Crece con 2–4 extractos por dialecto y trimestre; limita
cada fuente a 500 palabras; deduplica con SHA-256 + shingles de 5 gramos;
mantén congelado `v1`. `sources.toml` + un script de descarga fuera de la CI
reproducen los extractos; sin PDFs, binarios ni corpus completos. Limita el
corpus a ~2 MB.

## 5. Trampas de dialecto

- **Voseo:** `vos tenés`, `sos`, `hablás`, `decís`, `vení`, `andá`, `decime`,
  `contame`, `fijate`; `ustedes` como plural informal. Nunca son erratas ni
  formas no estándar; añádelos al diccionario de AR y prueba las tres
  configuraciones.
- **Leísmo:** la RAE acepta `le/les` para un objeto directo masculino de persona
  (`A Juan le vi`; el plural es menos frecuente pero aceptado). No lo señales.
  `la dije` (laísmo) y `lo dije a ella` (loísmo) son errores; solo regúlalos con
  contexto claro.
- **Léxico regional:** `ordenador/computadora`, `móvil/celular`,
  `coche/carro/auto`, `piso/departamento`, `nevera/refrigerador`,
  `patata/papa`, `zumo/jugo`, `bolígrafo/lapicero/pluma`, `gafas/lentes`,
  `conducir/manejar`, `subte/metro`, `colectivo/autobús/camión`,
  `banqueta/acera/vereda`, `palta/aguacate`, `frutilla/fresa`,
  `plata/lana/dinero`. Acepta todas.
- **`solo/sólo`:** la norma moderna escribe `solo`; la tilde solo en ambigüedad
  real. Acepta ambas; nunca como error de ortografía. El texto del BOE de 1978
  tiene `sólo`/`éstas/aquéllos`: úsalo como verdadero negativo, no como objetivo
  de corrección.
- **Demostrativos:** `este/ese/aquel` sin tilde; `éste/ése/aquél` aparece en
  prosa legal o histórica. Acéptalos; sin autocorrección.
- **Acentos de contexto:** `aún/aun`, `más/mas`, `tú/tu`, `mí/mi`, `sí/si`,
  `dé/de`, `sé/se`, `qué/que`, `cómo/como`, `dónde/donde`, `cuándo/cuando`,
  `porqué/porque/por qué/por que`. Requieren POS/contexto.
- **`el agua/hacha/águila`:** los femeninos con /a/ tónica inicial llevan `el`,
  pero `la misma`, `las aguas`; prueba las excepciones.
- **Plurales impersonales:** `hubieron`/`habían` frente a sujeto plural (`Ellos
  habían llegado`); `hubieron de` = `tuvieron que`; `habemos` restringido.
  Prueba ambas direcciones.
- **`dequeísmo`/`queísmo`:** incluye disparadores de voseo (`decís`, `pensás`) y
  el correcto `me di cuenta de que`.
- **`sino` frente a `si no`:** `No solo… sino también` frente a `Si no querés,
  no vayas`.
- **Género/uso regional:** `el/la sida`, `el/la internet`, `el/la COVID` varían;
  evita reglas. `coger` es tabú en AR/MX pero no es gramática. `guagua` = bebé
  en Chile, autobús en el Caribe; nunca corrijas sinónimos.

**Próximos pasos:** mover los cuatro archivos manuales a `gold/` ya está hecho;
añadir 6–9 extractos CC BY/PD por dialecto; añadir un caso por regla (103) y 30
negativos de dialecto; ampliar el recorrido y los presupuestos; y fijar los
primeros presupuestos/línea base.
